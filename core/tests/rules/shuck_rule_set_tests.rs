// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

// shuck4rust's rules, built for one configuration.

use stern4rust::rules::shuck_rule_set::ShuckRuleSet;
use stern4rust::settings::config::Config;
use stern4rust::traits::rule_set::RuleSet;

fn names_of(config: &Config) -> Vec<&'static str> {
    rule_set()
        .rules(config)
        .iter()
        .map(|rule| rule.name())
        .collect()
}

fn rule_set() -> ShuckRuleSet {
    ShuckRuleSet::new()
}

// readable-source first: its failure explains every other rule's silence on
// the same file.
#[test]
fn rules_begin_with_readable_source() {
    // Arrange & Act
    let names = names_of(&Config::default());

    // Assert
    assert_eq!(names.first(), Some(&"readable-source"));
}

// the tests of a workspace and their reach alone, in report order: every rule the tool has, configured or not.
#[test]
fn rules_hold_every_shuck4rust_rule_in_report_order() {
    // Arrange & Act
    let names = names_of(&Config::default());

    // Assert
    assert_eq!(
        names,
        [
            "readable-source",
            "arrange-act-assert",
            "behaviour-tests",
            "public-or-private",
            "test-file-structure",
            "test-naming",
            "tested-public-api",
            "timeless-tests",
        ]
    );
}
