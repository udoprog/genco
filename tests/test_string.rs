use genco::prelude::*;

#[test]
fn test_quoted() -> genco::fmt::Result {
    let t: dart::Tokens = quote!($[str](Hello $($(quoted("World")))));
    assert_eq!("\"Hello ${\"World\"}\"", t.to_string()?);

    let t: dart::Tokens = quote!($[str](Hello "World"));
    assert_eq!("\"Hello \\\"World\\\"\"", t.to_string()?);

    let t: dart::Tokens = quote!($[str](Hello $(World)));
    assert_eq!("\"Hello $World\"", t.to_string()?);

    let t: js::Tokens = quote!($[str](Hello $(World)));
    assert_eq!("`Hello ${World}`", t.to_string()?);
    Ok(())
}

#[test]
fn test_string_in_string_in() -> genco::fmt::Result {
    let t: dart::Tokens = quote!($[str](Hello $($[str]($($[str](World))))));
    assert_eq!("\"Hello ${\"${\"World\"}\"}\"", t.to_string()?);

    let t: js::Tokens = quote!($[str](Hello $($[str]($($[str](World))))));
    assert_eq!("`Hello ${`${\"World\"}`}`", t.to_string()?);
    Ok(())
}

#[test]
fn test_nested_quoted() -> genco::fmt::Result {
    let l2: js::Tokens = quote!(b $(quoted("c")) d);
    let t: js::Tokens = quote!($(quoted(l2)) + 1);
    assert_eq!("\"b \\\"c\\\" d\" + 1", t.to_string()?);

    let l2: js::Tokens = quote!(b $(quoted("c\"\\")) d);
    let t: js::Tokens = quote!($(quoted(l2)) + 1);
    assert_eq!("\"b \\\"c\\\\\\\"\\\\\\\\\\\" d\" + 1", t.to_string()?);

    let l3: js::Tokens = quote!(y $(quoted("z")) w);
    let l2: js::Tokens = quote!(x $(quoted(l3)) v);
    let t: js::Tokens = quote!($(quoted(l2)) + 1);
    assert_eq!("\"x \\\"y \\\\\\\"z\\\\\\\" w\\\" v\" + 1", t.to_string()?);
    Ok(())
}

#[test]
fn test_nested_quoted_in_str() -> genco::fmt::Result {
    let l2: js::Tokens = quote!(b $(quoted("c")) d);
    let t: js::Tokens = quote!($[str](a $($(quoted(l2))) e) + 1);
    assert_eq!("`a ${\"b \\\"c\\\" d\"} e` + 1", t.to_string()?);

    let l3: js::Tokens = quote!(y $(quoted("z")) w);
    let l2: js::Tokens = quote!(x $(quoted(l3)) v);
    let t: js::Tokens = quote!($[str](a $($(quoted(l2))) e) + 1);
    assert_eq!(
        "`a ${\"x \\\"y \\\\\\\"z\\\\\\\" w\\\" v\"} e` + 1",
        t.to_string()?
    );
    Ok(())
}

#[test]
fn test_str_in_nested_quoted() -> genco::fmt::Result {
    let l2: js::Tokens = quote!(b $[str](c) d);
    let t: js::Tokens = quote!($(quoted(l2)) + 1);
    assert_eq!("\"b \\\"c\\\" d\" + 1", t.to_string()?);

    let l3: js::Tokens = quote!(y $[str](z) w);
    let l2: js::Tokens = quote!(x $(quoted(l3)) v);
    let t: js::Tokens = quote!($(quoted(l2)) + 1);
    assert_eq!("\"x \\\"y \\\\\\\"z\\\\\\\" w\\\" v\" + 1", t.to_string()?);

    let l3: js::Tokens = quote!($[str](y "z" w));
    let l2: js::Tokens = quote!(x $(quoted(l3)) v);
    let t: js::Tokens = quote!($(quoted(l2)) + 1);
    assert_eq!(
        "\"x \\\"\\\\\\\"y \\\\\\\\\\\\\\\"z\\\\\\\\\\\\\\\" w\\\\\\\"\\\" v\" + 1",
        t.to_string()?
    );
    Ok(())
}

#[test]
fn test_interpolation_in_groups() -> genco::fmt::Result {
    let bar = "baz";
    let t: js::Tokens = quote!($[str](foo ($bar) [$[const](bar)] {$(bar)} $(bar)));
    assert_eq!("`foo (${bar}) [baz] {${bar}} ${bar}`", t.to_string()?);

    let t: dart::Tokens = quote!($[str](foo ($(a + b))));
    assert_eq!("\"foo (${a + b})\"", t.to_string()?);

    let t: js::Tokens = quote!($[str](($($[str]([x]))) {$($[str]({$b}))}));
    assert_eq!("`(${\"[x]\"}) {${`{${b}}`}}`", t.to_string()?);
    Ok(())
}

#[test]
fn test_nested_groups() -> genco::fmt::Result {
    let t: js::Tokens = quote!($[str](a(b[c{$d}], [[e]]) f));
    assert_eq!("`a(b[c{${d}}], [[e]]) f`", t.to_string()?);
    Ok(())
}

#[test]
fn test_format_braces() -> genco::fmt::Result {
    let t: rust::Tokens = quote!($[str](Hello {name}));
    assert_eq!("\"Hello {name}\"", t.to_string()?);

    let t: rust::Tokens = quote!($[str]({} {0:>8.3} {name:?} {{literal}}));
    assert_eq!("\"{} {0:>8.3} {name:?} {{literal}}\"", t.to_string()?);
    Ok(())
}

#[test]
fn test_whitespace_in_groups() -> genco::fmt::Result {
    let t: js::Tokens = quote!($[str](( a ) [  $b  ] {c } { d} ( ) [] { } {}));
    assert_eq!("`( a ) [  ${b}  ] {c } { d} ( ) [] { } {}`", t.to_string()?);
    Ok(())
}

#[test]
fn test_escape_in_groups() -> genco::fmt::Result {
    let t: js::Tokens = quote!($[str](($$) [$$a] {$${b}}));
    assert_eq!("\"($) [$a] {\\${b}}\"", t.to_string()?);
    Ok(())
}

#[test]
fn test_dart_shorthand_needs_identifier() -> genco::fmt::Result {
    let t: dart::Tokens = quote!($[str]($(a.b)));
    assert_eq!("\"${a.b}\"", t.to_string()?);

    let t: dart::Tokens = quote!($[str]($(foo())));
    assert_eq!("\"${foo()}\"", t.to_string()?);

    let value = "a$b";
    let t: dart::Tokens = quote!($[str]($($value)));
    assert_eq!("\"${a$b}\"", t.to_string()?);

    let value = "1a";
    let t: dart::Tokens = quote!($[str]($($value)));
    assert_eq!("\"${1a}\"", t.to_string()?);

    let t: dart::Tokens = quote!($[str]($(_a1) $(this) $(true) $(null)));
    assert_eq!("\"$_a1 $this ${true} ${null}\"", t.to_string()?);
    Ok(())
}

#[test]
fn test_dart_shorthand_followed_by_text() -> genco::fmt::Result {
    let t: dart::Tokens = quote!($[str]($(name)ly));
    assert_eq!("\"${name}ly\"", t.to_string()?);

    let t: dart::Tokens = quote!($[str]($(name)_ $(name)2 $name$[const]("s")));
    assert_eq!("\"${name}_ ${name}2 ${name}s\"", t.to_string()?);

    let t: dart::Tokens = quote!($[str]($(a)$(b) $(c).d $(e)-f $(g)é $(h)$$ $(i)"j"));
    assert_eq!("\"$a$b $c.d $e-f $gé $h\\$ $i\\\"j\\\"\"", t.to_string()?);

    let suffix = "ly";
    let t: dart::Tokens = quote!($[str]($(name)$[const](suffix)));
    assert_eq!("\"${name}ly\"", t.to_string()?);

    let empty = "";
    let t: dart::Tokens = quote!($[str]($(name)$[const](empty)ly));
    assert_eq!("\"${name}ly\"", t.to_string()?);

    let t: dart::Tokens = quote!($[str]($(name)$[const](empty)));
    assert_eq!("\"$name\"", t.to_string()?);

    let import = dart::import("package:a/a.dart", "A");
    let t: dart::Tokens = quote!($[str]($(name)$[const](import)));
    assert_eq!("\"${name}A\"", t.to_string()?);
    Ok(())
}

#[test]
fn test_whitespace_around_interpolation() -> genco::fmt::Result {
    let t: js::Tokens = quote!($[str]($(foo )|$( foo )|$(a + b )|));
    assert_eq!("`${foo}|${foo}|${a + b}|`", t.to_string()?);

    let t: dart::Tokens = quote!($[str]($( foo )));
    assert_eq!("\"$foo\"", t.to_string()?);
    Ok(())
}

#[test]
fn test_multiline_interpolation() -> genco::fmt::Result {
    let t: js::Tokens = quote!($[str](a $(foo(
        x,
        y)) b));
    assert_eq!("`a ${foo(\nx,\ny)} b`", t.to_string()?);

    let t: js::Tokens = quote!($[str]($((a,
        b))));
    assert_eq!("`${(a,\nb)}`", t.to_string()?);
    Ok(())
}
