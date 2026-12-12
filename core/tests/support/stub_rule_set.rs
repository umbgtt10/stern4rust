// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use crate::support::stub_rule::StubRule;
use stern4rust::rule::Rule;
use stern4rust::settings::config::Config;
use stern4rust::traits::rule_set::RuleSet;

// Four rules in report order: two that need nothing, one waiting for a
// manifest's licence and one waiting for a header -- the two things a run can
// be without.
pub struct StubRuleSet;

impl RuleSet for StubRuleSet {
    fn rules(&self, config: &Config) -> Vec<Box<dyn Rule>> {
        vec![
            Box::new(StubRule::new("plain")),
            Box::new(StubRule::new("other")),
            Box::new(StubRule::needing(
                "licensed",
                "needs a licence",
                config.manifest_license.is_some(),
            )),
            Box::new(StubRule::needing(
                "headed",
                "needs a header",
                !config.expected_header.is_empty(),
            )),
        ]
    }
}
