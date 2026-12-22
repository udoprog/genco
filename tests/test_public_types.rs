use genco::lang::Lang;
use genco::prelude::*;
use genco::tokens::{static_literal, ItemRef, Iter, IterLang, StaticLiteral};

struct Named<'a, L>
where
    L: Lang,
{
    iter: Iter<'a, L::Item>,
    iter_lang: IterLang<'a, L>,
    literal: StaticLiteral,
}

#[test]
fn iterator_types_can_be_named() {
    let tokens: rust::Tokens = quote!(foo);

    let mut named = Named {
        iter: tokens.iter(),
        iter_lang: tokens.iter_lang(),
        literal: static_literal("bar"),
    };

    let item: Option<ItemRef<'_, _>> = named.iter.next();
    assert!(item.is_some());
    assert!(named.iter_lang.next().is_none());

    let tokens: rust::Tokens = quote!($(named.literal));
    assert_eq!(Ok("bar"), tokens.to_string().as_deref());
}
