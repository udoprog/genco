//! Specialization for Nix code generation.
//!
//! Writing a file adds a header for the imports used by the tokens, including
//! those used inside the values of [variables][variable()]: the function
//! arguments, followed by `with` statements and a `let` block.

use core::fmt::Write as _;

use alloc::collections::BTreeSet;
use alloc::string::ToString;
use alloc::vec::Vec;

use crate as genco;
use crate::fmt;
use crate::quote_in;
use crate::tokens::ItemStr;

/// Tokens of Nix code.
pub type Tokens = crate::Tokens<Nix>;

impl_lang! {
    /// The Nix language.
    pub Nix {
        type Config = Config;
        type Format = Format;
        type Item = Import;

        fn write_quoted(out: &mut fmt::Formatter<'_>, input: &str) -> fmt::Result {
            // Nix strings only know a few escapes, everything else is written
            // as it is.
            let mut chars = input.chars().peekable();

            while let Some(c) = chars.next() {
                match c {
                    '\n' => out.write_str("\\n")?,
                    '\r' => out.write_str("\\r")?,
                    '\t' => out.write_str("\\t")?,
                    '"' => out.write_str("\\\"")?,
                    '\\' => out.write_str("\\\\")?,
                    // Would otherwise start an interpolation. A `{` may follow a
                    // trailing `$` from the next literal.
                    '$' if matches!(chars.peek(), None | Some('{')) => out.write_str("\\$")?,
                    c => out.write_char(c)?,
                }
            }

            Ok(())
        }

        fn format_file(
            tokens: &Tokens,
            out: &mut fmt::Formatter<'_>,
            config: &Self::Config,
        ) -> fmt::Result {
            let mut header = Tokens::new();
            let mut imports = Vec::new();
            collect_imports(tokens, &mut imports);

            if !config.scoped {
                Self::arguments(&mut header, &imports);
            }
            Self::withs(&mut header, &imports);
            Self::imports(&mut header, &imports);
            let format = Format::default();
            header.format(out, config, &format)?;
            tokens.format(out, config, &format)?;
            Ok(())
        }
    }

    Import(Import) {
        fn format(&self, out: &mut fmt::Formatter<'_>, _: &Config, _: &Format) -> fmt::Result {
            match self {
                Import::Argument(import) => out.write_str(&import.0)?,
                Import::Inherit(import) => out.write_str(&import.name)?,
                Import::Variable(import) => out.write_str(&import.name)?,
                Import::With(import) => out.write_str(&import.name)?,
            }
            Ok(())
        }
    }
}

/// Something imported into a Nix file, which is written as its name.
#[derive(Debug, Clone, Hash, PartialOrd, Ord, PartialEq, Eq)]
pub enum Import {
    /// A function argument, see [argument()].
    Argument(ImportArgument),
    /// An inherited name, see [inherit()].
    Inherit(ImportInherit),
    /// A variable and its value, see [variable()].
    Variable(ImportVariable),
    /// A name brought into scope by `with`, see [with()].
    With(ImportWith),
}

/// A function argument, see [argument()].
#[derive(Debug, Clone, Hash, PartialOrd, Ord, PartialEq, Eq)]
pub struct ImportArgument(ItemStr);

/// An inherited name, see [inherit()].
#[derive(Debug, Clone, Hash, PartialOrd, Ord, PartialEq, Eq)]
pub struct ImportInherit {
    /// Path
    path: ItemStr,
    /// Name
    name: ItemStr,
}

/// A variable and its value, see [variable()].
#[derive(Debug, Clone, Hash, PartialOrd, Ord, PartialEq, Eq)]
pub struct ImportVariable {
    /// Name
    name: ItemStr,
    /// Value
    value: Tokens,
}

/// A name brought into scope by `with`, see [with()].
#[derive(Debug, Clone, Hash, PartialOrd, Ord, PartialEq, Eq)]
pub struct ImportWith {
    /// Argument
    argument: ItemStr,
    /// Name
    name: ItemStr,
}

/// State used while formatting Nix, which is empty.
#[derive(Debug, Default)]
pub struct Format {}

/// Nix formatting configuration.
#[derive(Debug, Default)]
pub struct Config {
    scoped: bool,
}

impl Config {
    /// Configure if the file is scoped, in which case the function arguments
    /// are left out of the header. `with` statements and the `let` block are
    /// still written.
    pub fn with_scoped(self, scoped: bool) -> Self {
        Self { scoped }
    }
}

/// Collect the imports used by the tokens, including those used by the values
/// of variables at any depth.
fn collect_imports<'a>(tokens: &'a Tokens, out: &mut Vec<&'a Import>) {
    for import in tokens.iter_lang() {
        out.push(import);

        if let Import::Variable(variable) = import {
            collect_imports(&variable.value, out);
        }
    }
}

impl Nix {
    fn arguments(out: &mut Tokens, imports: &[&Import]) {
        let mut arguments = BTreeSet::new();

        for import in imports {
            let path = match import {
                Import::Argument(argument) => {
                    arguments.insert(argument.0.to_string());
                    continue;
                }
                Import::Inherit(inherit) => &inherit.path,
                Import::With(with) => &with.argument,
                Import::Variable(..) => continue,
            };

            if let Some(a) = path.split('.').next() {
                arguments.insert(a.to_string());
            }
        }

        out.append("{");
        out.push();
        out.indent();

        for argument in arguments {
            quote_in!(*out => $argument,);
            out.push();
        }

        out.append("...");
        out.push();

        out.unindent();
        out.append("}:");
        out.push();

        out.line();
    }

    fn withs(out: &mut Tokens, imports: &[&Import]) {
        let mut withs = BTreeSet::new();

        for import in imports {
            if let Import::With(with) = import {
                withs.insert(&with.argument);
            }
        }

        if withs.is_empty() {
            return;
        }

        for name in withs {
            quote_in!(*out => with $name;);
            out.push();
        }

        out.line();
    }

    fn imports(out: &mut Tokens, imports: &[&Import]) {
        let mut inherits = BTreeSet::new();
        let mut variables = BTreeSet::new();

        for import in imports {
            match import {
                Import::Inherit(inherit) => {
                    inherits.insert((&inherit.path, &inherit.name));
                }
                Import::Variable(variable) => {
                    variables.insert((&variable.name, &variable.value));
                }
                _ => (),
            }
        }

        if inherits.is_empty() && variables.is_empty() {
            return;
        }

        out.append("let");
        out.push();
        out.indent();

        for (path, name) in inherits {
            quote_in!(*out => inherit ($path) $name;);
            out.push();
        }

        for (name, value) in variables {
            quote_in!(*out => $name = $value;);
            out.push();
        }

        out.unindent();
        out.append("in");
        out.push();

        out.line();
    }
}

/// Use a function argument.
///
/// Writes `name` to the function arguments of the header, and `name` where it
/// is used.
///
/// ```
/// use genco::prelude::*;
///
/// let cell = nix::argument("cell");
///
/// let toks = quote! {
///     $cell
/// };
///
/// assert_eq!(
///     vec![
///         "{",
///         "    cell,",
///         "    ...",
///         "}:",
///         "",
///         "cell",
///     ],
///     toks.to_file_vec()?
/// );
/// # Ok::<_, genco::fmt::Error>(())
/// ```
pub fn argument<M>(name: M) -> Import
where
    M: Into<ItemStr>,
{
    Import::Argument(ImportArgument(name.into()))
}

/// Inherit `name` from `path`.
///
/// Writes `inherit (path) name;` to the `let` block of the header and the first
/// component of `path` to the function arguments, and `name` where it is used.
///
/// ```
/// use genco::prelude::*;
///
/// let nixpkgs = nix::inherit("inputs", "nixpkgs");
///
/// let toks = quote! {
///     $nixpkgs
/// };
///
/// assert_eq!(
///     vec![
///         "{",
///         "    inputs,",
///         "    ...",
///         "}:",
///         "",
///         "let",
///         "    inherit (inputs) nixpkgs;",
///         "in",
///         "",
///         "nixpkgs",
///     ],
///     toks.to_file_vec()?
/// );
/// # Ok::<_, genco::fmt::Error>(())
/// ```
pub fn inherit<M, N>(path: M, name: N) -> Import
where
    M: Into<ItemStr>,
    N: Into<ItemStr>,
{
    Import::Inherit(ImportInherit {
        path: path.into(),
        name: name.into(),
    })
}

/// Define a variable.
///
/// Writes `name = value;` to the `let` block of the header along with anything
/// imported by `value`, and `name` where it is used.
///
/// ```
/// use genco::prelude::*;
///
/// let nixpkgs = &nix::inherit("inputs", "nixpkgs");
///
/// let pkgs = nix::variable("pkgs", quote! {
///     import $nixpkgs {
///         inherit ($nixpkgs) system;
///         config.allowUnfree = true;
///     }
/// });
///
/// let toks = quote! {
///     $pkgs
/// };
///
/// assert_eq!(
///     vec![
///         "{",
///         "    inputs,",
///         "    ...",
///         "}:",
///         "",
///         "let",
///         "    inherit (inputs) nixpkgs;",
///         "    pkgs = import nixpkgs {",
///         "        inherit (nixpkgs) system;",
///         "        config.allowUnfree = true;",
///         "    };",
///         "in",
///         "",
///         "pkgs"
///     ],
///     toks.to_file_vec()?
/// );
/// # Ok::<_, genco::fmt::Error>(())
/// ```
pub fn variable<M, N>(name: M, value: N) -> Import
where
    M: Into<ItemStr>,
    N: Into<Tokens>,
{
    Import::Variable(ImportVariable {
        name: name.into(),
        value: value.into(),
    })
}

/// Use `name` from the set `argument`.
///
/// Writes `with argument;` to the header and the first component of `argument`
/// to the function arguments, and `name` where it is used.
///
/// ```
/// use genco::prelude::*;
///
/// let concat_map = nix::with("inputs.nixpkgs.lib", "concatMap");
/// let list_to_attrs = nix::with("inputs.nixpkgs.lib", "listToAttrs");
///
/// let toks = quote! {
///     $list_to_attrs $concat_map
/// };
///
/// assert_eq!(
///     vec![
///         "{",
///         "    inputs,",
///         "    ...",
///         "}:",
///         "",
///         "with inputs.nixpkgs.lib;",
///         "",
///         "listToAttrs concatMap",
///     ],
///     toks.to_file_vec()?
/// );
/// # Ok::<_, genco::fmt::Error>(())
/// ```
pub fn with<M, N>(argument: M, name: N) -> Import
where
    M: Into<ItemStr>,
    N: Into<ItemStr>,
{
    Import::With(ImportWith {
        argument: argument.into(),
        name: name.into(),
    })
}
