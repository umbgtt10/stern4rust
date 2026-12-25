// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use alloc::boxed::Box;
use alloc::vec::Vec;

use crate::rule::Rule;
use crate::settings::config::Config;

// Every rule a tool has, in report order, built for one package's
// configuration out of whatever the tool worked out from the workspace. The
// catalog narrows it; nothing else builds a rule.
pub trait RuleSet {
    fn rules(&self, config: &Config) -> Vec<Box<dyn Rule>>;
}
