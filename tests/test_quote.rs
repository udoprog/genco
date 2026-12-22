use genco::prelude::*;

#[test]
fn test_quote() -> genco::fmt::Result {
    let test = quoted("one");

    let tokens: rust::Tokens = quote! {
        fn test() -> u32 {
            println!("{}", $(test));

            42
        }
    };

    assert_eq!(
        "fn test() -> u32 {\n    println!(\"{}\", \"one\");\n\n    42\n}",
        tokens.to_string()?
    );

    let tokens: rust::Tokens = quote! {
        fn test() -> u32 {
            println!("{}", $(quoted("two")));

            42
        }
    };

    assert_eq!(
        "fn test() -> u32 {\n    println!(\"{}\", \"two\");\n\n    42\n}",
        tokens.to_string()?
    );

    let tokens: rust::Tokens = quote! {
        fn test() -> u32 {
            println!("{}", $$(quoted("two")));

            42
        }
    };

    assert_eq!(
        "fn test() -> u32 {\n    println!(\"{}\", $(quoted(\"two\")));\n\n    42\n}",
        tokens.to_string()?
    );

    Ok(())
}

#[test]
fn test_tight_quote() -> genco::fmt::Result {
    let a = "foo";
    let b = "bar";
    let c = "baz";
    let tokens: rust::Tokens = quote!($(a)$(b)$(c));
    assert_eq!("foobarbaz", tokens.to_string()?);
    Ok(())
}

#[test]
fn test_escape() -> genco::fmt::Result {
    let tokens: rust::Tokens = quote!($$$$ $$ $$$$ $$$$ $$ $$ $$[test]);
    assert_eq!("$$ $ $$ $$ $ $ $[test]", tokens.to_string()?);

    Ok(())
}

#[test]
fn test_scope() -> genco::fmt::Result {
    let tokens: rust::Tokens = quote! {
        // Nested factory.
        $(ref tokens {
            quote_in!(*tokens => fn test() -> u32 { 42 });
        })
    };

    assert_eq!("fn test() -> u32 { 42 }", tokens.to_string()?);

    Ok(())
}

/// Forwarded tokens are located where the caller wrote them, which is after the
/// tokens written in the macro itself.
#[test]
fn test_forwarded_tokens() -> genco::fmt::Result {
    macro_rules! followed_by {
        ($($t:tt)*) => {
            quote!($($t)* tail)
        };
    }

    macro_rules! lines {
        ($($t:tt)*) => {
            quote! {
                $($t)*
                tail
                more
            }
        };
    }

    macro_rules! block {
        ($($t:tt)*) => {
            quote! {
                $($t)*
                tail {
                    field
                }
                more
            }
        };
    }

    macro_rules! group {
        ($($t:tt)*) => {
            quote!(($($t)*) [$($t)*] {$($t)*})
        };
    }

    // A `$` can only reach `quote!` from a `macro_rules!` macro by being passed
    // in by the caller.
    macro_rules! match_arm {
        ($d:tt $($t:tt)*) => {
            quote!($d(match true { true => ($($t)*), false => () }))
        };
    }

    macro_rules! loop_join {
        ($d:tt $($t:tt)*) => {
            quote!($d(for n in 0..2 join ($($t)*) => $d(n)))
        };
    }

    let tokens: rust::Tokens = followed_by!(head);
    assert_eq!("head tail", tokens.to_string()?);

    let tokens: rust::Tokens = followed_by!(a b);
    assert_eq!("a b tail", tokens.to_string()?);

    let tokens: rust::Tokens = lines!(head);
    assert_eq!("head tail\nmore", tokens.to_string()?);

    let tokens: rust::Tokens = block!(head);
    assert_eq!("head tail {\n    field\n}\nmore", tokens.to_string()?);

    let tokens: rust::Tokens = match_arm!($ head);
    assert_eq!("head", tokens.to_string()?);

    // Jumping forward to the caller still breaks lines, so ignore whitespace.
    let squash = |tokens: rust::Tokens| -> genco::fmt::Result<String> {
        Ok(tokens.to_string()?.split_whitespace().collect())
    };

    assert_eq!("(head)[head]{head}", squash(group!(head))?);
    assert_eq!("0,1", squash(loop_join!($,))?);

    Ok(())
}

/// Every token of a doc comment is located at the whole comment.
#[test]
#[rustfmt::skip]
fn test_block_doc_comment() -> genco::fmt::Result {
    let tokens: rust::Tokens = quote! {
        /** one
two */
        fn f() {}
    };
    assert_eq!("#[doc=\" one\\ntwo \"]\nfn f() {}", tokens.to_string()?);
    Ok(())
}
