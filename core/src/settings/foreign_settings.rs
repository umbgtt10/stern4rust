// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use alloc::string::ToString;
use alloc::vec::Vec;

use crate::settings::run_failure::RunFailure;
use crate::settings::setting::Setting;

// What a tool refuses: the settings it was given and does not read. Each is
// another tool's, and a run that ignored it would look exactly like one that
// applied it -- the reason an unknown key is refused at all.
pub struct ForeignSettings {
    owned: Vec<Setting>,
    tool: &'static str,
}

impl ForeignSettings {
    pub fn new(tool: &'static str, owned: Vec<Setting>) -> Self {
        Self { owned, tool }
    }

    // `place` is where the settings were given: a config file's path, or the
    // command line.
    pub fn refuse(&self, place: &str, given: &[Setting]) -> Result<(), RunFailure> {
        let foreign: Vec<Setting> = given
            .iter()
            .copied()
            .filter(|setting| !self.owned.contains(setting))
            .collect();
        if foreign.is_empty() {
            return Ok(());
        }
        Err(RunFailure::ForeignSettings {
            place: place.to_string(),
            settings: foreign,
            tool: self.tool,
        })
    }
}
