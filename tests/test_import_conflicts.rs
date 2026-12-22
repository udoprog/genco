use genco::fmt;
use genco::prelude::*;

fn file_vec<L>(tokens: &Tokens<L>, config: &L::Config) -> fmt::Result<Vec<String>>
where
    L: genco::lang::Lang,
{
    let mut w = fmt::VecWriter::new();
    let fmt = fmt::Config::from_lang::<L>();
    tokens.format_file(&mut w.as_formatter(&fmt), config)?;
    Ok(w.into_vec())
}

#[test]
fn test_kotlin_same_name() -> fmt::Result {
    let a = kotlin::import("a", "Foo");
    let b = kotlin::import("b", "Foo");

    let toks: kotlin::Tokens = quote! {
        $b
        $a
    };

    assert_eq!(
        vec!["import a.Foo", "", "b.Foo", "Foo"],
        toks.to_file_vec()?
    );

    Ok(())
}

#[test]
fn test_java_lang_same_name() -> fmt::Result {
    let lang = java::import("java.lang", "Integer");
    let foo = java::import("foo", "Integer");

    let toks: java::Tokens = quote! {
        $lang
        $foo
    };

    assert_eq!(
        vec!["import foo.Integer;", "", "java.lang.Integer", "Integer"],
        toks.to_file_vec()?
    );

    Ok(())
}

#[test]
fn test_java_own_package_same_name() -> fmt::Result {
    let other = java::import("a", "Foo");
    let own = java::import("b", "Foo");
    let lang = java::import("java.lang", "Foo");

    let toks: java::Tokens = quote! {
        $other
        $own
        $lang
    };

    let config = java::Config::default().with_package("b");

    assert_eq!(
        vec!["package b;", "", "a.Foo", "Foo", "java.lang.Foo"],
        file_vec(&toks, &config)?
    );

    Ok(())
}

#[test]
fn test_kotlin_own_package_same_name() -> fmt::Result {
    let other = kotlin::import("a", "Foo");
    let own = kotlin::import("b", "Foo");

    let toks: kotlin::Tokens = quote! {
        $other
        $own
    };

    let config = kotlin::Config::default().with_package("b");

    assert_eq!(
        vec!["package b", "", "a.Foo", "Foo"],
        file_vec(&toks, &config)?
    );

    Ok(())
}

#[test]
fn test_csharp_own_namespace_same_name() -> fmt::Result {
    let other = csharp::import("A", "Foo");
    let own = csharp::import("B", "Foo");

    let toks: csharp::Tokens = quote! {
        $other
        $own
    };

    let config = csharp::Config::default().with_namespace("B");

    assert_eq!(
        vec!["namespace B {", "    A.Foo", "    Foo", "}"],
        file_vec(&toks, &config)?
    );

    Ok(())
}

#[test]
fn test_csharp_enclosing_namespace_same_name() -> fmt::Result {
    let other = csharp::import("A", "Foo");
    let outer = csharp::import("B", "Foo");

    let toks: csharp::Tokens = quote! {
        $other
        $outer
    };

    let config = csharp::Config::default().with_namespace("B.C");

    assert_eq!(
        vec![
            "using B;",
            "",
            "namespace B.C {",
            "    A.Foo",
            "    Foo",
            "}"
        ],
        file_vec(&toks, &config)?
    );

    Ok(())
}

#[test]
fn test_csharp_ambiguous_name() -> fmt::Result {
    let a = csharp::import("A", "Foo");
    let b = csharp::import("B", "Foo");
    // Requires `using B;`, which also brings `B.Foo` into scope.
    let bar = csharp::import("B", "Bar");

    let toks: csharp::Tokens = quote! {
        $a
        $b
        $bar
    };

    assert_eq!(
        vec!["using A;", "using B;", "", "A.Foo", "B.Foo", "Bar"],
        toks.to_file_vec()?
    );

    Ok(())
}

#[test]
fn test_go_alias() -> fmt::Result {
    let text = go::import("text/template", "Template").with_alias("text");
    let html = go::import("html/template", "Template").with_alias("html");

    let toks: go::Tokens = quote! {
        $text
        $html
    };

    assert_eq!(
        vec![
            "import html \"html/template\"",
            "import text \"text/template\"",
            "",
            "text.Template",
            "html.Template",
        ],
        toks.to_file_vec()?
    );

    Ok(())
}

#[test]
fn test_go_dot_and_blank_alias() -> fmt::Result {
    let println = go::import("fmt", "Println").with_alias(".");
    let png = go::import("image/png", "Decode").with_alias("_");

    let toks: go::Tokens = quote! {
        $(register(png))
        $println
    };

    assert_eq!(
        vec!["import . \"fmt\"", "import _ \"image/png\"", "", "Println",],
        toks.to_file_vec()?
    );

    Ok(())
}

#[test]
fn test_go_major_version() -> fmt::Result {
    let int_n = go::import("math/rand/v2", "IntN");
    let n = go::import("math/rand/v2", "N").with_alias("rand");
    let scale = go::import("k8s.io/api/autoscaling/v10", "Scale");
    let marshal = go::import("gopkg.in/yaml.v3", "Marshal");
    let check = go::import("gopkg.in/check.v1", "C");

    let toks: go::Tokens = quote! {
        $int_n
        $n
        $scale
        $marshal
        $check
    };

    assert_eq!(
        vec![
            "import check \"gopkg.in/check.v1\"",
            "import yaml \"gopkg.in/yaml.v3\"",
            "import autoscaling \"k8s.io/api/autoscaling/v10\"",
            "import rand \"math/rand/v2\"",
            "",
            "rand.IntN",
            "rand.N",
            "autoscaling.Scale",
            "yaml.Marshal",
            "check.C",
        ],
        toks.to_file_vec()?
    );

    Ok(())
}

#[test]
fn test_go_not_a_major_version() -> fmt::Result {
    let pod = go::import("k8s.io/api/core/v1", "Pod");
    let a = go::import("example.com/v0", "A");
    let b = go::import("example.com/v02", "B");
    let c = go::import("example.com/foo.v3", "C");
    let d = go::import("v2", "D");

    let toks: go::Tokens = quote! {
        $pod
        $a
        $b
        $c
        $d
    };

    assert_eq!(
        vec![
            "import \"example.com/foo.v3\"",
            "import \"example.com/v0\"",
            "import \"example.com/v02\"",
            "import \"k8s.io/api/core/v1\"",
            "import \"v2\"",
            "",
            "v1.Pod",
            "v0.A",
            "v02.B",
            "foo.v3.C",
            "v2.D",
        ],
        toks.to_file_vec()?
    );

    Ok(())
}

#[test]
fn test_go_alias_over_major_version() -> fmt::Result {
    let int_n = go::import("math/rand/v2", "IntN").with_alias("random");

    let toks: go::Tokens = quote!($int_n);

    assert_eq!(
        vec!["import random \"math/rand/v2\"", "", "random.IntN"],
        toks.to_file_vec()?
    );

    Ok(())
}
