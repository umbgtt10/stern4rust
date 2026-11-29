// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use alloc::string::String;

// An item whose visibility is neither `pub` nor private, methods apart: what it
// is, with its article -- "a struct", "an import" --, its name, the line naming
// it, the form it was written in, and what holds it where something does:
// `impl Store`, `union Word`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RestrictedItem {
    pub kind: &'static str,
    pub name: String,
    pub line: usize,
    pub visibility: String,
    pub owner: Option<String>,
}
