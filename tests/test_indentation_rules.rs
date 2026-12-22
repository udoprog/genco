use genco::prelude::*;

#[test]
fn test_indentation_rules() -> genco::fmt::Result {
    let rule1: Tokens<Rust> = quote!(fn     test());

    let rule2: Tokens<Rust> = quote! {
        fn test() {
            println!("Hello...");


            println!("... World!");
        }
    };

    let rule3: Tokens<Rust> = quote! {
        fn test() {
            println!("Hello...");
            println!("... World!");
        }
    };

    assert_eq!("fn test()", rule1.to_string()?);

    assert_eq!(
        "fn test() {\n    println!(\"Hello...\");\n\n    println!(\"... World!\");\n}",
        rule2.to_string()?
    );

    assert_eq!(
        "fn test() {\n    println!(\"Hello...\");\n    println!(\"... World!\");\n}",
        rule3.to_string()?
    );

    Ok(())
}

/// The indentation of a first line which shares its line with the macro call is
/// unknown, so a second line further left becomes the new base.
#[test]
fn test_second_line_further_left() -> genco::fmt::Result {
    let t: Tokens<Rust> = quote!(return
        x
        y);
    assert_eq!("return\nx\ny", t.to_string()?);

    let t: Tokens<Rust> = quote!(return

        x
        y);
    assert_eq!("return\n\nx\ny", t.to_string()?);

    let t: Tokens<Rust> = quote!(return
        x
            y
        z);
    assert_eq!("return\nx\n    y\nz", t.to_string()?);

    let t: Tokens<Rust> = quote!(return

        x
            y);
    assert_eq!("return\n\nx\n    y", t.to_string()?);

    // Every line further left than the base moves it.
    let t: Tokens<Rust> = quote!(a
        b
    c

d);
    assert_eq!("a\nb\nc\n\nd", t.to_string()?);

    Ok(())
}

#[test]
fn test_second_line_further_left_in_quote_in() -> genco::fmt::Result {
    let mut t = Tokens::<Rust>::new();
    quote_in!(t => return
        x
        y);
    assert_eq!("return\nx\ny", t.to_string()?);

    let mut t = Tokens::<Rust>::new();
    quote_in!(t => return

        x
        y);
    assert_eq!("return\n\nx\ny", t.to_string()?);

    let mut t = Tokens::<Rust>::new();
    quote_in!(t => return
        x
            y);
    assert_eq!("return\nx\n    y", t.to_string()?);

    Ok(())
}

#[test]
fn test_second_line_further_left_in_str() -> genco::fmt::Result {
    let t: js::Tokens = quote!($[str]($(return
        x
        y)));
    assert_eq!("`${return\nx\ny}`", t.to_string()?);

    let t: js::Tokens = quote!($[str]($(return

        x
        y)));
    assert_eq!("`${return\n\nx\ny}`", t.to_string()?);

    let t: js::Tokens = quote!($[str]($(return
        x
            y)));
    // The indented block is closed by a line break of its own.
    assert_eq!("`${return\nx\n    y\n}`", t.to_string()?);

    Ok(())
}

/// Line breaks just inside of the parentheses of a match arm or a `join` only
/// delimit the quoted text, and are not part of it.
#[test]
fn test_line_breaks_inside_parentheses() -> genco::fmt::Result {
    let t: Tokens<Rust> = quote!(a $(match true {
        true => (
            b
        ),
        false => (),
    }) c);
    assert_eq!("a b c", t.to_string()?);

    let t: Tokens<Rust> = quote!($(for n in 0..2 join (
        ,
    ) => $n));
    assert_eq!("0,1", t.to_string()?);

    // Between the lines of the quoted text they are kept.
    let t: Tokens<Rust> = quote!($(match true {
        true => (return
            x),
        false => (),
    }));
    assert_eq!("return\nx", t.to_string()?);

    Ok(())
}
