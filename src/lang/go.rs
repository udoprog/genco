//! Specialization for Go code generation.
//!
//! # Examples
//!
//! Basic example:
//!
//! ```rust
//! use genco::prelude::*;
//!
//! let toks: go::Tokens = quote! {
//!     func foo(v string) string {
//!         return v + ", World"
//!     }
//!
//!     func main() {
//!         foo("Hello")
//!     }
//! };
//!
//! assert_eq!(
//!     vec![
//!         "func foo(v string) string {",
//!         "    return v + \", World\"",
//!         "}",
//!         "",
//!         "func main() {",
//!         "    foo(\"Hello\")",
//!         "}",
//!     ],
//!     toks.to_file_vec()?
//! );
//! # Ok::<_, genco::fmt::Error>(())
//! ```
//!
//! String quoting in Go:
//!
//! ```rust
//! use genco::prelude::*;
//!
//! let toks: go::Tokens = quote!("start π 😊 \n \x7f end");
//! assert_eq!("\"start \\u03c0 \\U0001f60a \\n \\x7f end\"", toks.to_string()?);
//! # Ok::<_, genco::fmt::Error>(())
//! ```

use core::fmt::Write as _;

use alloc::collections::BTreeSet;

use crate as genco;
use crate::fmt;
use crate::quote_in;
use crate::tokens::{quoted, ItemStr};

const MODULE_SEP: &str = "/";
const SEP: &str = ".";

/// Tokens container specialization for Go.
pub type Tokens = crate::Tokens<Go>;

impl_lang! {
    /// Language specialization for Go.
    pub Go {
        type Config = Config;
        type Format = Format;
        type Item = Import;

        fn write_quoted(out: &mut fmt::Formatter<'_>, input: &str) -> fmt::Result {
            // From: https://golang.org/src/strconv/quote.go
            for c in input.chars() {
                match c {
                    '\u{0007}' => out.write_str("\\a")?,
                    '\u{0008}' => out.write_str("\\b")?,
                    '\u{000c}' => out.write_str("\\f")?,
                    '\n' => out.write_str("\\n")?,
                    '\r' => out.write_str("\\r")?,
                    '\t' => out.write_str("\\t")?,
                    '\u{000b}' => out.write_str("\\v")?,
                    '"' => out.write_str("\\\"")?,
                    '\\' => out.write_str("\\\\")?,
                    c if c.is_ascii_control() => write!(out, "\\x{:02x}", c as u32)?,
                    c if c.is_ascii() => out.write_char(c)?,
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
            let mut header = Tokens::new();

            if let Some(package) = &config.package {
                quote_in!(header => package $package);
                header.line();
            }

            Self::imports(&mut header, tokens);
            let format = Format::default();
            header.format(out, config, &format)?;
            tokens.format(out, config, &format)?;
            Ok(())
        }
    }

    Import(Import) {
        fn format(&self, out: &mut fmt::Formatter<'_>, _: &Config, _: &Format) -> fmt::Result {
            let package = match &self.alias {
                // a dot import brings names into scope without a prefix.
                Some(alias) if &**alias == SEP => None,
                Some(alias) => Some(&**alias),
                None => self.module.rsplit(MODULE_SEP).next(),
            };

            if let Some(package) = package {
                out.write_str(package)?;
                out.write_str(SEP)?;
            }

            out.write_str(&self.name)?;
            Ok(())
        }
    }
}

/// The import of a Go type `import "foo/bar"`.
///
/// Created using the [import()] function.
#[derive(Debug, Clone, Hash, PartialOrd, Ord, PartialEq, Eq)]
pub struct Import {
    /// Module of the imported name.
    module: ItemStr,
    /// Name imported.
    name: ItemStr,
    /// Name the module is imported as.
    alias: Option<ItemStr>,
}

impl Import {
    /// Import the module under another name, like `import t "text/template"`.
    ///
    /// # Examples
    ///
    /// ```
    /// use genco::prelude::*;
    ///
    /// let text = go::import("text/template", "Template").with_alias("text");
    /// let html = go::import("html/template", "Template");
    ///
    /// let toks = quote! {
    ///     var a $text
    ///     var b $html
    /// };
    ///
    /// assert_eq!(
    ///     vec![
    ///         "import \"html/template\"",
    ///         "import text \"text/template\"",
    ///         "",
    ///         "var a text.Template",
    ///         "var b template.Template",
    ///     ],
    ///     toks.to_file_vec()?
    /// );
    /// # Ok::<_, genco::fmt::Error>(())
    /// ```
    pub fn with_alias<A>(self, alias: A) -> Self
    where
        A: Into<ItemStr>,
    {
        Self {
            alias: Some(alias.into()),
            ..self
        }
    }
}

/// Format for Go.
#[derive(Debug, Default)]
pub struct Format {}

/// Config data for Go.
#[derive(Debug, Default)]
pub struct Config {
    package: Option<ItemStr>,
}

impl Config {
    /// Configure the specified package.
    pub fn with_package<P: Into<ItemStr>>(self, package: P) -> Self {
        Self {
            package: Some(package.into()),
        }
    }
}

impl Go {
    fn imports(out: &mut Tokens, tokens: &Tokens) {
        let mut modules = BTreeSet::new();

        for import in tokens.iter_lang() {
            modules.insert((&import.module, import.alias.as_ref()));
        }

        if modules.is_empty() {
            return;
        }

        for (module, alias) in modules {
            match alias {
                Some(alias) => quote_in!(*out => import $alias $(quoted(module))),
                None => quote_in!(*out => import $(quoted(module))),
            }

            out.push();
        }

        out.line();
    }
}

/// The import of a Go type `import "foo/bar"`.
///
/// Names are prefixed with the last element of the module path. Two modules
/// ending in the same element, like `text/template` and `html/template`, don't
/// compile together unless one is given another name with
/// [`Import::with_alias`].
///
/// # Examples
///
/// ```
/// use genco::prelude::*;
///
/// let ty = go::import("foo/bar", "Debug");
///
/// let toks = quote! {
///     $ty
/// };
///
/// assert_eq!(
///     vec![
///        "import \"foo/bar\"",
///        "",
///        "bar.Debug",
///     ],
///     toks.to_file_vec()?
/// );
/// # Ok::<_, genco::fmt::Error>(())
/// ```
pub fn import<M, N>(module: M, name: N) -> Import
where
    M: Into<ItemStr>,
    N: Into<ItemStr>,
{
    Import {
        module: module.into(),
        name: name.into(),
        alias: None,
    }
}
