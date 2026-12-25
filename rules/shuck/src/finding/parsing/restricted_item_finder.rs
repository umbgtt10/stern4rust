// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use alloc::format;
use alloc::string::String;
use alloc::string::ToString;
use alloc::vec::Vec;
use core::slice::from_ref;

use proc_macro2::Ident;
use proc_macro2::Span;
use quote::ToTokens;
use syn::ForeignItem;
use syn::ImplItem;
use syn::Item;
use syn::ItemForeignMod;
use syn::ItemImpl;
use syn::ItemUnion;
use syn::Visibility;

use crate::finding::model::restricted_item::RestrictedItem;
use stern4rust::finding::parsing::item_naming::ItemNaming;
use stern4rust::finding::parsing::signatures::written_visibility::WrittenVisibility;
use stern4rust::finding::parsing::syntax::inline_module::InlineModule;

// Every item of a file written `pub(crate)`, `pub(super)`, `pub(self)` or
// `pub(in ...)`, inline modules included: types, traits, functions, modules,
// statics, imports, what a foreign block declares, a union's fields, and the
// constants and types of an inherent impl.
//
// Three are left to the rule that judges them already: a method, which
// RestrictedMethodFinder finds; a constant at the file's top level, which is
// shared-constants'; and a struct's field, which is records-and-objects'.
pub struct RestrictedItemFinder;

impl RestrictedItemFinder {
    pub const IMPORT: &'static str = "an import";

    pub fn find(items: &[Item]) -> Vec<RestrictedItem> {
        items
            .iter()
            .filter(|item| !matches!(item, Item::Const(_)))
            .flat_map(|item| InlineModule::flatten(from_ref(item)))
            .flat_map(Self::at)
            .collect()
    }

    fn associated(block: &ItemImpl) -> Vec<RestrictedItem> {
        block
            .items
            .iter()
            .filter_map(|inner| match inner {
                ImplItem::Const(constant) => {
                    Self::named("an associated constant", &constant.vis, &constant.ident)
                }
                ImplItem::Type(alias) => {
                    Self::named("an associated type", &alias.vis, &alias.ident)
                }
                _ => None,
            })
            .collect()
    }

    fn at(item: &Item) -> Vec<RestrictedItem> {
        let inner = match item {
            Item::ForeignMod(block) => Self::foreign(block),
            Item::Impl(block) if block.trait_.is_none() => Self::held_by(
                &format!("impl {}", ItemNaming::implemented_type(&block.self_ty)),
                Self::associated(block),
            ),
            Item::Union(union) => {
                Self::held_by(&format!("union {}", union.ident), Self::fields(union))
            }
            _ => Vec::new(),
        };
        Self::declared(item)
            .or_else(|| Self::imported(item))
            .into_iter()
            .chain(inner)
            .collect()
    }

    fn declared(item: &Item) -> Option<RestrictedItem> {
        match item {
            Item::Const(inner) => Self::named("a constant", &inner.vis, &inner.ident),
            Item::Enum(inner) => Self::named("an enum", &inner.vis, &inner.ident),
            Item::Fn(inner) => Self::named("a function", &inner.vis, &inner.sig.ident),
            Item::Mod(inner) => Self::named("a module", &inner.vis, &inner.ident),
            Item::Static(inner) => Self::named("a static", &inner.vis, &inner.ident),
            Item::Struct(inner) => Self::named("a struct", &inner.vis, &inner.ident),
            Item::Trait(inner) => Self::named("a trait", &inner.vis, &inner.ident),
            Item::TraitAlias(inner) => Self::named("a trait alias", &inner.vis, &inner.ident),
            Item::Type(inner) => Self::named("a type alias", &inner.vis, &inner.ident),
            Item::Union(inner) => Self::named("a union", &inner.vis, &inner.ident),
            _ => None,
        }
    }

    fn fields(union: &ItemUnion) -> Vec<RestrictedItem> {
        union
            .fields
            .named
            .iter()
            .filter_map(|field| Self::named("a union field", &field.vis, field.ident.as_ref()?))
            .collect()
    }

    fn foreign(block: &ItemForeignMod) -> Vec<RestrictedItem> {
        block
            .items
            .iter()
            .filter_map(|inner| match inner {
                ForeignItem::Fn(function) => {
                    Self::named("a foreign function", &function.vis, &function.sig.ident)
                }
                ForeignItem::Static(value) => {
                    Self::named("a foreign static", &value.vis, &value.ident)
                }
                ForeignItem::Type(opaque) => {
                    Self::named("a foreign type", &opaque.vis, &opaque.ident)
                }
                _ => None,
            })
            .collect()
    }

    fn held_by(owner: &str, items: Vec<RestrictedItem>) -> Vec<RestrictedItem> {
        items
            .into_iter()
            .map(|item| RestrictedItem {
                owner: Some(owner.to_string()),
                ..item
            })
            .collect()
    }

    // An import has no identifier of its own, so it is named by what it
    // imports, as written but for the spaces a token stream puts round `::`.
    fn imported(item: &Item) -> Option<RestrictedItem> {
        match item {
            Item::ExternCrate(inner) => Self::named("an extern crate", &inner.vis, &inner.ident),
            Item::Use(inner) => Self::restricted(
                Self::IMPORT,
                &inner.vis,
                inner
                    .tree
                    .to_token_stream()
                    .to_string()
                    .replace(" :: ", "::")
                    .replace(" ,", ","),
                inner.use_token.span,
            ),
            _ => None,
        }
    }

    fn named(kind: &'static str, visibility: &Visibility, name: &Ident) -> Option<RestrictedItem> {
        Self::restricted(kind, visibility, name.to_string(), name.span())
    }

    fn restricted(
        kind: &'static str,
        visibility: &Visibility,
        name: String,
        at: Span,
    ) -> Option<RestrictedItem> {
        WrittenVisibility::restricted(visibility).map(|visibility| RestrictedItem {
            kind,
            name,
            line: at.start().line,
            visibility,
            owner: None,
        })
    }
}
