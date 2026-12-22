use genco::fmt;
use genco::prelude::*;

/// Render the specifier used to import `module` from the file at `module_path`.
fn specifier(module_path: Option<&str>, module: js::Module) -> fmt::Result<String> {
    let import = js::import(module, "Foo");
    let toks: js::Tokens = quote!($import);

    let mut config = js::Config::default();

    if let Some(module_path) = module_path {
        config = config.with_module_path(module_path);
    }

    let mut w = fmt::VecWriter::new();
    let format = fmt::Config::from_lang::<JavaScript>();
    toks.format_file(&mut w.as_formatter(&format), &config)?;

    let lines = w.into_vec();
    let line = lines.first().map(String::as_str).unwrap_or_default();
    let specifier = line.split('"').nth(1).unwrap_or_default();
    Ok(specifier.to_owned())
}

fn path(module_path: Option<&str>, path: &str) -> fmt::Result<String> {
    specifier(module_path, js::Module::Path(path.into()))
}

#[test]
fn relative_to_the_directory_of_the_module() -> fmt::Result {
    let from = Some("foo/baz.js");

    assert_eq!("./bar.js", path(from, "foo/bar.js")?);
    assert_eq!("./sub/bar.js", path(from, "foo/sub/bar.js")?);
    assert_eq!("../bar.js", path(from, "bar.js")?);
    assert_eq!("../other/bar.js", path(from, "other/bar.js")?);
    assert_eq!(".", path(from, "foo")?);
    assert_eq!("..", path(Some("foo/sub/baz.js"), "foo")?);
    Ok(())
}

#[test]
fn module_path_at_the_root() -> fmt::Result {
    let from = Some("baz.js");

    assert_eq!("./bar.js", path(from, "bar.js")?);
    assert_eq!("./foo/bar.js", path(from, "foo/bar.js")?);
    assert_eq!("../bar.js", path(from, "../bar.js")?);
    Ok(())
}

#[test]
fn without_a_module_path() -> fmt::Result {
    assert_eq!("./bar.js", path(None, "bar.js")?);
    assert_eq!("./foo/bar.js", path(None, "foo/bar.js")?);
    assert_eq!("./bar.js", path(None, "./bar.js")?);
    assert_eq!("../bar.js", path(None, "../bar.js")?);
    assert_eq!("/bar.js", path(None, "/bar.js")?);
    Ok(())
}

#[test]
fn global_modules_are_unchanged() -> fmt::Result {
    for from in [None, Some("foo/baz.js")] {
        assert_eq!("react", specifier(from, "react".into())?);
        assert_eq!("foo/bar.js", specifier(from, "foo/bar.js".into())?);
    }

    Ok(())
}
