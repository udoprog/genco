use genco::fmt;
use genco::prelude::*;

#[test]
fn test_c_escapes() -> fmt::Result {
    let t: c::Tokens = quote!($(quoted("\u{c}\u{b}\u{11}\u{12}\u{14}")));
    assert_eq!("\"\\f\\v\\021\\022\\024\"", t.to_string()?);

    let t: c::Tokens = quote!($(quoted("\u{1}abc\u{0}1\u{7f}f")));
    assert_eq!("\"\\001abc\\0001\\177f\"", t.to_string()?);

    let t: c::Tokens = quote!($(quoted("\u{80}\u{9f}\u{a0}")));
    assert_eq!("\"\u{80}\u{9f}\\u00a0\"", t.to_string()?);
    Ok(())
}

#[test]
fn test_c_trigraphs() -> fmt::Result {
    let t: c::Tokens = quote!($(quoted("? a?b ??= ????/")));
    assert_eq!("\"\\? a?b ?\\?= ?\\?\\?\\?/\"", t.to_string()?);

    // Parts which only form a trigraph together.
    let t: c::Tokens = quote!($(quoted(quote!($("a?")$("?=")))));
    assert_eq!("\"a?\\?=\"", t.to_string()?);

    let t: python::Tokens = quote!($(quoted("??=")));
    assert_eq!("\"??=\"", t.to_string()?);
    Ok(())
}

#[test]
fn test_python_escapes() -> fmt::Result {
    let t: python::Tokens = quote!($(quoted("\u{c}\u{b}\u{11}\u{12}\u{1}a")));
    assert_eq!("\"\\f\\v\\021\\022\\001a\"", t.to_string()?);
    Ok(())
}

#[test]
fn test_csharp_escapes() -> fmt::Result {
    let t: csharp::Tokens = quote!($(quoted("\u{c}\u{b}\u{11}\u{12}")));
    assert_eq!("\"\\f\\v\\u0011\\u0012\"", t.to_string()?);

    let t: csharp::Tokens = quote!($(quoted("\u{1}abc\u{0}1\u{80}")));
    assert_eq!("\"\\u0001abc\\u00001\\u0080\"", t.to_string()?);
    Ok(())
}

#[test]
fn test_go_escapes() -> fmt::Result {
    let t: go::Tokens = quote!($(quoted("it's")));
    assert_eq!("\"it's\"", t.to_string()?);

    let t: go::Tokens = quote!($(quoted("\u{c}\u{b}\u{11}\u{12}\u{1}a")));
    assert_eq!("\"\\f\\v\\x11\\x12\\x01a\"", t.to_string()?);
    Ok(())
}

#[test]
fn test_nix_escapes() -> fmt::Result {
    let t: nix::Tokens = quote!($(quoted("π 😊 \u{1} \u{7f} \u{80} '")));
    assert_eq!("\"π 😊 \u{1} \u{7f} \u{80} '\"", t.to_string()?);

    let t: nix::Tokens = quote!($(quoted("\" \\ \n \r \t")));
    assert_eq!("\"\\\" \\\\ \\n \\r \\t\"", t.to_string()?);

    let t: nix::Tokens = quote!($(quoted("${x} $${y} $z {w} $")));
    assert_eq!("\"\\${x} $\\${y} $z {w} \\$\"", t.to_string()?);
    Ok(())
}

#[test]
fn test_js_escapes() -> fmt::Result {
    let t: js::Tokens = quote!($(quoted("\u{c}\u{b}\u{11}\u{12}\u{0}1")));
    assert_eq!("\"\\f\\v\\x11\\x12\\x001\"", t.to_string()?);

    let t: js::Tokens = quote!($(quoted("`${x} $y")));
    assert_eq!("\"\\`\\${x} $y\"", t.to_string()?);

    let t: js::Tokens = quote!($[str]($[const]("`${x}") $(y)));
    assert_eq!("`\\`\\${x} ${y}`", t.to_string()?);

    let dollar = "$";
    let t: js::Tokens = quote!($[str]($[const](dollar){x} $(y)));
    assert_eq!("`\\${x} ${y}`", t.to_string()?);
    Ok(())
}

#[test]
fn test_dart_escapes() -> fmt::Result {
    let t: dart::Tokens = quote!($(quoted("\u{c}\u{b}\u{11}\u{12}")));
    assert_eq!("\"\\f\\v\\x11\\x12\"", t.to_string()?);
    Ok(())
}

#[test]
fn test_java_escapes() -> fmt::Result {
    let t: java::Tokens = quote!($(quoted("\u{c}\u{b}\u{12}\u{14}")));
    assert_eq!("\"\\f\\u000b\\u0012\\u0014\"", t.to_string()?);
    Ok(())
}
