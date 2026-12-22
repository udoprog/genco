use std::io;

use crate::fmt;

/// Helper struct to format a token stream to an underlying writer implementing
/// [`io::Write`].
///
/// # Examples
///
/// ```
/// use genco::prelude::*;
/// use genco::fmt;
///
/// let map = rust::import("std::collections", "HashMap");
///
/// let tokens: rust::Tokens = quote! {
///     let mut m = $map::new();
///     m.insert(1u32, 2u32);
/// };
///
/// // Vec<u8> implements std::io::Write
/// let mut w = fmt::IoWriter::new(Vec::<u8>::new());
///
/// let fmt = fmt::Config::from_lang::<Rust>();
/// let config = rust::Config::default();
/// // Default format state for Rust.
/// let format = rust::Format::default();
///
/// tokens.format(&mut w.as_formatter(&fmt), &config, &format)?;
///
/// let vector = w.into_inner();
/// let string = std::str::from_utf8(&vector)?;
///
/// assert_eq!("let mut m = HashMap::new();\nm.insert(1u32, 2u32);", string);
/// # Ok::<_, anyhow::Error>(())
/// ```
///
/// Formatting only reports a [`fmt::Error`], so use
/// [`take_error()`][Self::take_error] to get the underlying I/O error:
///
/// ```
/// use std::io;
///
/// use genco::prelude::*;
/// use genco::fmt;
///
/// let tokens: rust::Tokens = quote!(fn main() {});
///
/// // An empty slice has no room for the output.
/// let mut buf = [0u8; 0];
/// let mut w = fmt::IoWriter::new(&mut buf[..]);
///
/// let fmt = fmt::Config::from_lang::<Rust>();
/// let config = rust::Config::default();
/// let format = rust::Format::default();
///
/// let result = tokens.format(&mut w.as_formatter(&fmt), &config, &format);
/// assert!(result.is_err());
///
/// let error = w.take_error().map(|e| e.kind());
/// assert_eq!(error, Some(io::ErrorKind::WriteZero));
/// ```
pub struct IoWriter<W>
where
    W: io::Write,
{
    writer: W,
    error: Option<io::Error>,
}

impl<W> IoWriter<W>
where
    W: io::Write,
{
    /// Construct a new line writer from the underlying writer.
    pub fn new(writer: W) -> Self {
        Self {
            writer,
            error: None,
        }
    }

    /// Convert into a formatter.
    pub fn as_formatter<'a>(&'a mut self, config: &'a fmt::Config) -> fmt::Formatter<'a> {
        fmt::Formatter::new(self, config)
    }

    /// Take the first I/O error encountered while writing, if any.
    pub fn take_error(&mut self) -> Option<io::Error> {
        self.error.take()
    }

    /// Convert into the inner writer.
    pub fn into_inner(self) -> W {
        self.writer
    }

    fn write_bytes(&mut self, bytes: &[u8]) -> core::fmt::Result {
        self.writer.write_all(bytes).map_err(|error| {
            self.error.get_or_insert(error);
            core::fmt::Error
        })
    }
}

impl<W> core::fmt::Write for IoWriter<W>
where
    W: io::Write,
{
    #[inline(always)]
    fn write_char(&mut self, c: char) -> core::fmt::Result {
        self.write_bytes(c.encode_utf8(&mut [0; 4]).as_bytes())
    }

    #[inline(always)]
    fn write_str(&mut self, s: &str) -> core::fmt::Result {
        self.write_bytes(s.as_bytes())
    }
}

impl<W> fmt::Write for IoWriter<W>
where
    W: io::Write,
{
    #[inline(always)]
    fn write_line(&mut self, config: &fmt::Config) -> fmt::Result {
        self.write_bytes(config.newline.as_bytes())
    }
}

#[cfg(test)]
mod tests {
    use core::fmt::Write as _;
    use std::io;

    use crate::fmt::{self, Write as _};

    /// Fails every write with the next of the given error kinds.
    struct Failing(&'static [io::ErrorKind]);

    impl io::Write for Failing {
        fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
            match self.0.split_first() {
                Some((&kind, rest)) => {
                    self.0 = rest;
                    Err(kind.into())
                }
                None => Ok(buf.len()),
            }
        }

        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }

    fn failing(kinds: &'static [io::ErrorKind]) -> super::IoWriter<Failing> {
        super::IoWriter::new(Failing(kinds))
    }

    #[test]
    fn keeps_first_error() {
        let mut w = failing(&[io::ErrorKind::BrokenPipe, io::ErrorKind::PermissionDenied]);

        assert!(w.write_str("a").is_err());
        assert!(w.write_str("b").is_err());

        let kind = w.take_error().map(|e| e.kind());
        assert_eq!(kind, Some(io::ErrorKind::BrokenPipe));
        assert!(w.take_error().is_none());
    }

    #[test]
    fn keeps_error_from_every_write() {
        let config = fmt::Config::from_lang::<()>();
        let kind = io::ErrorKind::BrokenPipe;

        let mut w = failing(&[io::ErrorKind::BrokenPipe]);
        assert!(w.write_char('a').is_err());
        assert_eq!(w.take_error().map(|e| e.kind()), Some(kind));

        let mut w = failing(&[io::ErrorKind::BrokenPipe]);
        assert!(w.write_line(&config).is_err());
        assert_eq!(w.take_error().map(|e| e.kind()), Some(kind));
    }
}
