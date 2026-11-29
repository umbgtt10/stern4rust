// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use alloc::format;
use alloc::string::String;
use alloc::string::ToString;
use alloc::vec::Vec;

use syn::Visibility;

// A restricted visibility as written, without the spaces a token stream puts
// in: `pub(crate)`, `pub(in crate::store)`. None for `pub` and for private.
pub struct WrittenVisibility;

impl WrittenVisibility {
    pub fn restricted(visibility: &Visibility) -> Option<String> {
        let Visibility::Restricted(restriction) = visibility else {
            return None;
        };
        let path = restriction
            .path
            .segments
            .iter()
            .map(|segment| segment.ident.to_string())
            .collect::<Vec<String>>()
            .join("::");
        Some(match restriction.in_token {
            Some(_) => format!("pub(in {path})"),
            None => format!("pub({path})"),
        })
    }
}
