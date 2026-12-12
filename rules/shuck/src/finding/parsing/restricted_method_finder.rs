// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use alloc::string::ToString;
use alloc::vec::Vec;

use syn::ImplItem;
use syn::ImplItemFn;
use syn::Item;
use syn::ItemImpl;

use crate::finding::model::restricted_method::RestrictedMethod;
use crate::finding::parsing::public_entry_point_finder::PublicEntryPointFinder;
use stern4rust::finding::parsing::impl_blocks::ImplBlocks;
use stern4rust::finding::parsing::item_naming::ItemNaming;
use stern4rust::finding::parsing::signatures::written_visibility::WrittenVisibility;

// The methods of a file's inherent impls written `pub(crate)`, `pub(super)`,
// `pub(self)` or `pub(in ...)`, inline modules included.
//
// Only inherent impls: a trait impl's methods take the trait's visibility and
// carry none of their own, however a parser reads them, and a free function is
// not a method. Each is named the way a call names it, so the rule can ask
// which other files call it.
pub struct RestrictedMethodFinder;

impl RestrictedMethodFinder {
    pub fn find(items: &[Item]) -> Vec<RestrictedMethod> {
        ImplBlocks::inherent(items)
            .into_iter()
            .flat_map(Self::in_block)
            .collect()
    }

    fn in_block(block: &ItemImpl) -> Vec<RestrictedMethod> {
        let owner = ItemNaming::implemented_type(&block.self_ty);
        block
            .items
            .iter()
            .filter_map(|inner| match inner {
                ImplItem::Fn(method) => Self::restricted(&owner, method),
                _ => None,
            })
            .collect()
    }

    fn restricted(owner: &str, method: &ImplItemFn) -> Option<RestrictedMethod> {
        WrittenVisibility::restricted(&method.vis).map(|visibility| {
            RestrictedMethod::new(
                PublicEntryPointFinder::of_signature(&method.sig),
                method.sig.ident.span().start().line,
                visibility,
                owner.to_string(),
            )
        })
    }
}
