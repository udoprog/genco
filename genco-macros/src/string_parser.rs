//! Helper to parse quoted strings.

use core::cell::{Cell, RefCell};
use core::fmt::Write;

use proc_macro2::extra::DelimSpan;
use proc_macro2::{Span, TokenStream, TokenTree};
use syn::parse::{ParseBuffer, ParseStream};
use syn::spanned::Spanned;
use syn::token;
use syn::Result;

use crate::ast::LiteralName;
use crate::cursor::{Cursor, LineColumn};
use crate::quote::parse_internal_function;
use crate::requirements::Requirements;
use crate::Ctxt;

/// Options for the parsed string.
#[derive(Default)]
pub(crate) struct Options {
    /// If the parsed string has any evaluation statements in it.
    pub(crate) has_eval: Cell<bool>,
}

fn adjust_start(start: LineColumn) -> LineColumn {
    LineColumn {
        line: start.line,
        column: start.column + 1,
    }
}

fn adjust_end(end: LineColumn) -> LineColumn {
    LineColumn {
        line: end.line,
        column: end.column.saturating_sub(1),
    }
}

struct Encoder<'a> {
    cx: &'a Ctxt,
    span: Span,
    cursor: Cell<Option<LineColumn>>,
    count: Cell<usize>,
    buf: RefCell<String>,
    stream: RefCell<TokenStream>,
    pub(crate) options: Options,
}

impl<'a> Encoder<'a> {
    pub fn new(cx: &'a Ctxt, cursor: LineColumn, span: Span) -> Self {
        Self {
            cx,
            span,
            cursor: Cell::new(Some(cursor)),
            count: Cell::new(0),
            buf: RefCell::new(String::new()),
            stream: RefCell::new(TokenStream::new()),
            options: Options::default(),
        }
    }

    pub(crate) fn finalize(self, end: LineColumn) -> Result<(Options, TokenStream)> {
        self.flush(Some(end), None)?;
        Ok((self.options, self.stream.into_inner()))
    }

    /// Encode a single character and replace the cursor with the given
    /// location.
    pub(crate) fn encode_char(&self, c: char, from: LineColumn, to: LineColumn) -> Result<()> {
        self.flush_whitespace(Some(from), Some(to))?;
        self.buf.borrow_mut().push(c);
        self.cursor.set(Some(to));
        Ok(())
    }

    /// Encode a string directly to the static buffer as an optimization.
    pub(crate) fn encode_str(
        &self,
        s: &str,
        from: LineColumn,
        to: Option<LineColumn>,
    ) -> Result<()> {
        self.flush_whitespace(Some(from), to)?;
        self.buf.borrow_mut().push_str(s);
        Ok(())
    }

    /// Eval the given identifier.
    pub(crate) fn eval_ident(
        &self,
        ident: &syn::Ident,
        from: LineColumn,
        to: Option<LineColumn>,
    ) -> Result<()> {
        let Ctxt { receiver, module } = self.cx;

        self.flush(Some(from), to)?;

        let ident = syn::LitStr::new(&ident.to_string(), ident.span());

        self.stream.borrow_mut().extend(q::quote! {
            #receiver.append(#module::__priv::open_eval());
            #receiver.append(#module::__priv::static_(#ident));
            #receiver.append(#module::__priv::close_eval());
        });

        self.options.has_eval.set(true);
        Ok(())
    }

    /// Eval the given expression.
    pub(crate) fn eval_stream(
        &self,
        expr: TokenStream,
        from: LineColumn,
        to: Option<LineColumn>,
    ) -> Result<()> {
        self.flush(Some(from), to)?;

        let Ctxt { receiver, module } = self.cx;

        self.stream.borrow_mut().extend(q::quote! {
            #receiver.append(#module::__priv::open_eval());
            #expr
            #receiver.append(#module::__priv::close_eval());
        });

        self.options.has_eval.set(true);
        Ok(())
    }

    /// Extend the content of the string with the given raw stream.
    pub(crate) fn raw_expr(
        &self,
        expr: &syn::Expr,
        from: LineColumn,
        to: Option<LineColumn>,
    ) -> Result<()> {
        self.flush(Some(from), to)?;

        let Ctxt { receiver, .. } = self.cx;

        self.stream.borrow_mut().extend(q::quote! {
            #receiver.append(#expr);
        });
        Ok(())
    }

    pub(crate) fn extend_tt(
        &self,
        tt: &TokenTree,
        from: LineColumn,
        to: Option<LineColumn>,
    ) -> Result<()> {
        self.flush_whitespace(Some(from), to)?;
        write!(self.buf.borrow_mut(), "{tt}").unwrap();
        Ok(())
    }

    /// Flush the outgoing buffer.
    pub fn flush(&self, from: Option<LineColumn>, to: Option<LineColumn>) -> Result<()> {
        let Ctxt { receiver, module } = self.cx;

        self.flush_whitespace(from, to)?;

        let lit = {
            let buf = self.buf.borrow();

            if buf.is_empty() {
                return Ok(());
            }

            syn::LitStr::new(buf.as_str(), self.span)
        };

        self.count.set(self.count.get().wrapping_add(1));

        self.stream.borrow_mut().extend(q::quote! {
            #receiver.append(#module::__priv::static_(#lit));
        });

        self.buf.borrow_mut().clear();
        Ok(())
    }

    /// Flush the outgoing buffer.
    pub(crate) fn flush_whitespace(
        &self,
        from: Option<LineColumn>,
        to: Option<LineColumn>,
    ) -> Result<()> {
        if let (Some(from), Some(cursor)) = (from, self.cursor.get()) {
            if cursor.line != from.line {
                return Err(syn::Error::new(
                    self.span,
                    "string interpolations may not contain line breaks",
                ));
            }

            for _ in 0..from.column.saturating_sub(cursor.column) {
                self.buf.borrow_mut().push(' ');
            }
        }

        self.cursor.set(to);
        Ok(())
    }
}

pub struct StringParser<'a> {
    cx: &'a Ctxt,
    start: LineColumn,
    end: LineColumn,
    span: Span,
}

impl<'a> StringParser<'a> {
    pub(crate) fn new(cx: &'a Ctxt, span: Span) -> Self {
        let cursor = Cursor::from_span(span);

        Self {
            cx,
            // Note: adjusting span since we expect the quoted string to be
            // withing a block, where the interior span is one character pulled
            // in in each direction.
            start: adjust_start(cursor.start),
            end: adjust_end(cursor.end),
            span,
        }
    }

    pub(crate) fn parse(self, input: ParseStream) -> Result<(Options, Requirements, TokenStream)> {
        let mut requirements = Requirements::default();
        let encoder = Encoder::new(self.cx, self.start, self.span);

        self.parse_inner(&encoder, &mut requirements, input)?;

        let (options, stream) = encoder.finalize(self.end)?;
        Ok((options, requirements, stream))
    }

    fn parse_inner(
        &self,
        encoder: &Encoder<'_>,
        requirements: &mut Requirements,
        input: ParseStream,
    ) -> Result<()> {
        while !input.is_empty() {
            if input.peek(syn::Token![$]) && input.peek2(syn::Token![$]) {
                let start = input.parse::<syn::Token![$]>()?;
                let escape = input.parse::<syn::Token![$]>()?;
                let start = Cursor::from_span(start.span());
                let escape = Cursor::from_span(escape.span());
                encoder.encode_char('$', start.start, escape.end)?;
                continue;
            }

            if input.peek(syn::Token![$]) {
                if let Some((name, content, [start, end])) = parse_internal_function(input)? {
                    match (name.as_literal_name(), content) {
                        (LiteralName::Ident("const"), Some(content)) => {
                            let start = Cursor::from_span(start);
                            let end = Cursor::from_span(end);

                            // Compile-time string optimization. A single,
                            // enclosed literal string can be added to the
                            // existing static buffer.
                            if is_lit_str_opt(content.fork())? {
                                let s = content.parse::<syn::LitStr>()?;
                                encoder.encode_str(&s.value(), start.start, Some(end.end))?;
                            } else {
                                let expr = content.parse::<syn::Expr>()?;
                                encoder.raw_expr(&expr, start.start, Some(end.end))?;
                            }
                        }
                        (literal_name, _) => {
                            return Err(syn::Error::new(
                                name.span(),
                                format!(
                                    "Unsupported [str] function {literal_name}, expected one of: const"
                                ),
                            ));
                        }
                    }
                } else {
                    let dollar = input.parse::<syn::Token![$]>()?;
                    let [start] = dollar.spans;

                    if !input.peek(token::Paren) {
                        let ident = input.parse::<syn::Ident>()?;
                        let start = Cursor::from_span(start.span());
                        let end = Cursor::from_span(ident.span()).end;
                        encoder.eval_ident(&ident, start.start, Some(end))?;
                        continue;
                    }

                    let content;
                    let end = syn::parenthesized!(content in input).span;

                    let (req, stream) = crate::quote::Quote::new(self.cx)
                        .with_span(content.span())
                        .parse(&content)?;
                    requirements.merge_with(req);
                    let start = Cursor::from_span(start.span());
                    let end = Cursor::from_span(end.span());
                    encoder.eval_stream(stream, start.start, Some(end.end))?;
                }

                continue;
            }

            // Groups are recursed into, so that their content is treated the
            // same as the rest of the string.
            if input.peek(token::Brace) {
                let content;
                let braces = syn::braced!(content in input);
                self.parse_group(encoder, requirements, ['{', '}'], braces.span, &content)?;
                continue;
            }

            if input.peek(token::Paren) {
                let content;
                let parens = syn::parenthesized!(content in input);
                self.parse_group(encoder, requirements, ['(', ')'], parens.span, &content)?;
                continue;
            }

            if input.peek(token::Bracket) {
                let content;
                let brackets = syn::bracketed!(content in input);
                self.parse_group(encoder, requirements, ['[', ']'], brackets.span, &content)?;
                continue;
            }

            let tt = input.parse::<TokenTree>()?;
            let cursor = Cursor::from_span(tt.span());
            encoder.extend_tt(&tt, cursor.start, Some(cursor.end))?;
        }

        Ok(())
    }

    fn parse_group(
        &self,
        encoder: &Encoder<'_>,
        requirements: &mut Requirements,
        [open, close]: [char; 2],
        span: DelimSpan,
        content: ParseStream,
    ) -> Result<()> {
        let start = Cursor::from_span(span.open());
        encoder.encode_char(open, start.start, start.end)?;

        self.parse_inner(encoder, requirements, content)?;

        let end = Cursor::from_span(span.close());
        encoder.encode_char(close, end.start, end.end)
    }
}

pub(crate) fn is_lit_str_opt(content: ParseBuffer<'_>) -> syn::Result<bool> {
    if content.parse::<Option<syn::LitStr>>()?.is_none() {
        return Ok(false);
    }

    Ok(content.is_empty())
}
