// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

#![no_std]
#![forbid(unsafe_code)]

extern crate alloc;

pub mod blank_lines;
pub mod finding;
pub mod leading_constants_rewriter;
pub mod ordered_impl_functions_rewriter;
pub mod rules;
pub mod stern_rule_set;
pub mod stern_tool;
