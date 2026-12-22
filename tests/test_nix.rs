use genco::fmt;
use genco::prelude::*;

#[test]
fn test_nix_nested_variables() -> fmt::Result {
    let f = &nix::with("lib.x", "f");
    let arg = &nix::argument("arg");
    let pkg = &nix::inherit("inputs.nixpkgs", "pkg");

    let innermost = &nix::variable("innermost", quote!($f $arg $pkg));
    let inner = &nix::variable("inner", quote!($innermost));
    let outer = nix::variable("outer", quote!($inner));

    let toks: nix::Tokens = quote!($outer);

    assert_eq!(
        vec![
            "{",
            "    arg,",
            "    inputs,",
            "    lib,",
            "    ...",
            "}:",
            "",
            "with lib.x;",
            "",
            "let",
            "    inherit (inputs.nixpkgs) pkg;",
            "    inner = innermost;",
            "    innermost = f arg pkg;",
            "    outer = inner;",
            "in",
            "",
            "outer",
        ],
        toks.to_file_vec()?
    );

    Ok(())
}
