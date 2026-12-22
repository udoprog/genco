use genco::fmt;
use genco::prelude::*;

#[test]
fn test_python_last_alias_option_wins() -> fmt::Result {
    let base = || python::import("collections", "namedtuple");

    for import in [
        base().qualified().with_alias("nt"),
        base().with_module_alias("c").with_alias("nt"),
    ] {
        let toks: python::Tokens = quote!($import);

        assert_eq!(
            vec!["from collections import namedtuple as nt", "", "nt"],
            toks.to_file_vec()?
        );
    }

    let toks: python::Tokens = quote!($(base().with_alias("nt").qualified()));

    assert_eq!(
        vec!["import collections", "", "collections.namedtuple"],
        toks.to_file_vec()?
    );

    let toks: python::Tokens = quote!($(base().with_alias("nt").with_module_alias("c")));

    assert_eq!(
        vec!["import collections as c", "", "c.namedtuple"],
        toks.to_file_vec()?
    );

    Ok(())
}

#[test]
fn test_rust_last_alias_option_wins() -> fmt::Result {
    let base = || rust::import("std::fmt", "Debug");

    for import in [
        base().qualified().with_alias("D"),
        base().with_module_alias("f").with_alias("D"),
        base().with_alias("D").direct(),
    ] {
        let toks: rust::Tokens = quote!($import);

        assert_eq!(
            vec!["use std::fmt::Debug as D;", "", "D"],
            toks.to_file_vec()?
        );
    }

    let toks: rust::Tokens = quote!($(base().with_alias("D").qualified()));

    assert_eq!(vec!["use std::fmt;", "", "fmt::Debug"], toks.to_file_vec()?);

    for import in [
        base().with_alias("D").with_module_alias("f"),
        base().with_module_alias("e").with_module_alias("f"),
        base().with_module_alias("f").qualified(),
    ] {
        let toks: rust::Tokens = quote!($import);

        assert_eq!(
            vec!["use std::fmt as f;", "", "f::Debug"],
            toks.to_file_vec()?
        );
    }

    let toks: rust::Tokens = quote!($(base().with_module_alias("f").direct()));

    assert_eq!(
        vec!["use std::fmt::Debug;", "", "Debug"],
        toks.to_file_vec()?
    );

    Ok(())
}

#[test]
fn test_dart_core_is_imported_when_aliased() -> fmt::Result {
    let toks: dart::Tokens = quote! {
        $(dart::import("dart:core", "int"))
        $(dart::import("dart:core", "int").with_alias("core"))
    };

    assert_eq!(
        vec![
            "import \"dart:core\";",
            "import \"dart:core\" as core;",
            "",
            "int",
            "core.int",
        ],
        toks.to_file_vec()?
    );

    // Without an alias it's imported implicitly.
    let toks: dart::Tokens = quote!($(dart::import("dart:core", "int")));
    assert_eq!(vec!["int"], toks.to_file_vec()?);

    Ok(())
}

#[test]
fn test_js_multiple_default_imports_from_one_module() -> fmt::Result {
    let toks: js::Tokens = quote! {
        $(js::import("m", "B").into_default())
        $(js::import("m", "A").into_default())
        $(js::import("m", "c"))
    };

    assert_eq!(
        vec![
            "import A, {c} from \"m\";",
            "import B from \"m\";",
            "",
            "B",
            "A",
            "c",
        ],
        toks.to_file_vec()?
    );

    Ok(())
}
