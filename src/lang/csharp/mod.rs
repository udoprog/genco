//! Specialization for Csharp code generation.
//!
//! # String Quoting in C#
//!
//! C# string literals support the C-style family of escapes. Control characters
//! without a short escape and non-ASCII characters are written as `\uXXXX` or
//! `\UXXXXXXXX`.
//!
//! ```rust
//! use genco::prelude::*;
//!
//! let toks: csharp::Tokens = quote!("start π 😊 \n \x7f end");
//! assert_eq!("\"start \\u03c0 \\U0001f60a \\n \\u007f end\"", toks.to_string()?);
//! # Ok::<_, genco::fmt::Error>(())
//! ```

mod block_comment;
mod comment;

use core::fmt::Write as _;

use alloc::collections::{BTreeMap, BTreeSet};
use alloc::string::{String, ToString};

use crate as genco;
use crate::fmt;
use crate::quote_in;
use crate::tokens::ItemStr;

pub use self::block_comment::BlockComment;
pub use self::comment::Comment;

/// Tokens container specialization for C#.
pub type Tokens = crate::Tokens<Csharp>;

impl_lang! {
    /// Language specialization for C#.
    pub Csharp {
        type Config = Config;
        type Format = Format;
        type Item = Import;

        fn write_quoted(out: &mut fmt::Formatter<'_>, input: &str) -> fmt::Result {
            // From: https://csharpindepth.com/articles/Strings
            for c in input.chars() {
                match c {
                    '\u{0007}' => out.write_str("\\a")?,
                    '\u{0008}' => out.write_str("\\b")?,
                    '\u{000c}' => out.write_str("\\f")?,
                    '\n' => out.write_str("\\n")?,
                    '\r' => out.write_str("\\r")?,
                    '\t' => out.write_str("\\t")?,
                    '\u{000b}' => out.write_str("\\v")?,
                    '\'' => out.write_str("\\'")?,
                    '"' => out.write_str("\\\"")?,
                    '\\' => out.write_str("\\\\")?,
                    c if c.is_ascii() && !c.is_ascii_control() => out.write_char(c)?,
                    // A `\x` escape would absorb any hex digits which follow it.
                    c if (c as u32) < 0x10000 => write!(out, "\\u{:04x}", c as u32)?,
                    c => write!(out, "\\U{:08x}", c as u32)?,
                }
            }

            Ok(())
        }

        fn format_file(
            tokens: &Tokens,
            out: &mut fmt::Formatter<'_>,
            config: &Self::Config,
        ) -> fmt::Result {
            let mut file: Tokens = Tokens::new();

            let mut format = Format::default();

            Self::imports(&mut file, tokens, config, &mut format.imported_names);

            if let Some(namespace) = &config.namespace {
                quote_in! { file =>
                    namespace $namespace {
                        $tokens
                    }
                }

                file.format(out, config, &format)?;
            } else {
                file.format(out, config, &format)?;
                tokens.format(out, config, &format)?;
            }

            Ok(())
        }
    }

    Import(Import) {
        fn format(&self, out: &mut fmt::Formatter<'_>, _: &Config, format: &Format) -> fmt::Result {
            let qualified = self.qualified
                || match format.imported_names.get(self.name.as_ref()) {
                    Some(resolved) => resolved.as_deref() != Some(self.namespace.as_ref()),
                    None => false,
                };

            if qualified {
                out.write_str(&self.namespace)?;
                out.write_str(SEP)?;
            }

            out.write_str(&self.name)?;
            Ok(())
        }
    }
}

/// Separator between types and modules in C#.
const SEP: &str = ".";

/// State using during formatting of C# language items.
#[derive(Debug, Default)]
pub struct Format {
    /// Maps a simple name to the namespace it refers to when written bare, or
    /// to `None` if writing it bare would be ambiguous.
    imported_names: BTreeMap<String, Option<String>>,
}

/// Config data for Csharp formatting.
#[derive(Debug, Default)]
pub struct Config {
    /// namespace to use.
    namespace: Option<ItemStr>,
}

impl Config {
    /// Set the namespace name to build.
    pub fn with_namespace<N>(self, namespace: N) -> Self
    where
        N: Into<ItemStr>,
    {
        Self {
            namespace: Some(namespace.into()),
        }
    }
}

/// The import of a C# type `using System.IO;`.
///
/// Created through the [import()] function.
#[derive(Debug, Clone, Hash, PartialOrd, Ord, PartialEq, Eq)]
pub struct Import {
    /// namespace of the class.
    namespace: ItemStr,
    /// Name  of class.
    name: ItemStr,
    /// Use as qualified type.
    qualified: bool,
}

impl Import {
    /// Make this type into a qualified type that is always used with a
    /// namespace.
    pub fn qualified(self) -> Self {
        Self {
            qualified: true,
            ..self
        }
    }
}

impl Csharp {
    fn imports(
        out: &mut Tokens,
        tokens: &Tokens,
        config: &Config,
        imported_names: &mut BTreeMap<String, Option<String>>,
    ) {
        let mut modules = BTreeSet::new();

        for import in tokens.iter_lang() {
            modules.insert((&*import.namespace, &*import.name));
        }

        if modules.is_empty() {
            return;
        }

        // Types in the configured namespace, or in one enclosing it, take
        // precedence over `using` directives. The nearest one wins.
        let mut declared = BTreeMap::new();
        let mut scope = config.namespace.as_deref();

        while let Some(namespace) = scope {
            for &(_, name) in modules.iter().filter(|(n, _)| *n == namespace) {
                declared.entry(name).or_insert(namespace);
            }

            scope = namespace.rsplit_once(SEP).map(|(parent, _)| parent);
        }

        let mut resolved = declared.clone();
        let mut used = BTreeSet::new();

        for &(namespace, name) in &modules {
            if Some(namespace) == config.namespace.as_deref() {
                continue;
            }

            // the name already refers to a type somewhere else.
            if *resolved.entry(name).or_insert(namespace) != namespace {
                continue;
            }

            if used.insert(namespace) {
                quote_in!(*out => using $namespace;);
                out.push();
            }
        }

        for (&name, &namespace) in &resolved {
            imported_names.insert(name.to_string(), Some(namespace.to_string()));
        }

        // A name found in two namespaces which are both in use is ambiguous.
        for (namespace, name) in modules {
            if used.contains(namespace)
                && !declared.contains_key(name)
                && resolved.get(name) != Some(&namespace)
            {
                imported_names.insert(name.to_string(), None);
            }
        }

        out.line();
    }
}

/// The import of a C# type `using System.IO;`.
///
/// A type is written with its namespace if its name alone would refer to another
/// type, or be ambiguous.
///
/// # Examples
///
/// ```
/// use genco::prelude::*;
///
/// let a = csharp::import("Foo.Bar", "A");
/// let b = csharp::import("Foo.Bar", "B");
/// let ob = csharp::import("Foo.Baz", "B");
///
/// let toks: Tokens<Csharp> = quote! {
///     $a
///     $b
///     $ob
/// };
///
/// assert_eq!(
///     vec![
///         "using Foo.Bar;",
///         "",
///         "A",
///         "B",
///         "Foo.Baz.B",
///     ],
///     toks.to_file_vec()?
/// );
/// # Ok::<_, genco::fmt::Error>(())
/// ```
pub fn import<P, N>(namespace: P, name: N) -> Import
where
    P: Into<ItemStr>,
    N: Into<ItemStr>,
{
    Import {
        namespace: namespace.into(),
        name: name.into(),
        qualified: false,
    }
}

/// Format an XML doc comment where each line is preceeded by `///`.
///
/// Despite its name, this does not produce a `/* */` block comment. Line breaks
/// in the input start a new `///` line.
///
/// # Examples
///
/// ```
/// use genco::prelude::*;
/// use std::iter;
///
/// let toks = quote! {
///     $(csharp::block_comment(vec!["Foo"]))
///     $(csharp::block_comment(iter::empty::<&str>()))
///     $(csharp::block_comment(vec!["Bar"]))
/// };
///
/// assert_eq!(
///     vec![
///         "/// Foo",
///         "/// Bar",
///     ],
///     toks.to_file_vec()?
/// );
/// # Ok::<_, genco::fmt::Error>(())
/// ```
pub fn block_comment<T>(comment: T) -> BlockComment<T>
where
    T: IntoIterator,
    T::Item: Into<ItemStr>,
{
    BlockComment(comment)
}

/// Format a comment where each line is preceeded by `//`.
///
/// Line breaks in the input start a new `//` line.
///
/// # Examples
///
/// ```
/// use genco::prelude::*;
///
/// let toks = quote! {
///     $(csharp::comment(&["Foo"]))
///     $(csharp::comment(&["Bar"]))
/// };
///
/// assert_eq!(
///     vec![
///         "// Foo",
///         "// Bar",
///     ],
///     toks.to_file_vec()?
/// );
/// # Ok::<_, genco::fmt::Error>(())
/// ```
pub fn comment<T>(comment: T) -> Comment<T>
where
    T: IntoIterator,
    T::Item: Into<ItemStr>,
{
    Comment(comment)
}
