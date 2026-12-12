// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use alloc::boxed::Box;
use alloc::vec;
use alloc::vec::Vec;

use crate::rules::source::public_or_private_rule::PublicOrPrivateRule;
use crate::rules::testing::arrange_act_assert_rule::ArrangeActAssertRule;
use crate::rules::testing::behaviour_tests_rule::BehaviourTestsRule;
use crate::rules::testing::test_file_structure_rule::TestFileStructureRule;
use crate::rules::testing::test_naming_rule::TestNamingRule;
use crate::rules::testing::tested_public_api_rule::TestedPublicApiRule;
use crate::rules::testing::timeless_tests_rule::TimelessTestsRule;
use stern4rust::readable_source_rule::ReadableSourceRule;
use stern4rust::rule::Rule;
use stern4rust::settings::config::Config;
use stern4rust::traits::rule_set::RuleSet;

// shuck4rust's rules, in report order: the tests of a workspace and their
// reach -- how a test is written, and what each public item is called by.
//
// readable-source comes first because it is the one rule whose failure
// explains every other rule's silence on the same file.
#[derive(Debug, Clone, Copy, Default)]
pub struct ShuckRuleSet;

impl ShuckRuleSet {
    pub fn new() -> Self {
        Self
    }
}

impl RuleSet for ShuckRuleSet {
    fn rules(&self, _config: &Config) -> Vec<Box<dyn Rule>> {
        vec![
            Box::new(ReadableSourceRule::new()),
            Box::new(ArrangeActAssertRule::new()),
            Box::new(BehaviourTestsRule::new()),
            Box::new(PublicOrPrivateRule::new()),
            Box::new(TestFileStructureRule::new()),
            Box::new(TestNamingRule::new()),
            Box::new(TestedPublicApiRule::new()),
            Box::new(TimelessTestsRule::new()),
        ]
    }
}
