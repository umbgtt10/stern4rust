// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

// grout4rust's rules, built for one configuration.

use stern4rust::finding::model::name_readers::NameReaders;
use stern4rust::finding::parsing::dependencies::dependency_holders::DependencyHolders;
use stern4rust::finding::parsing::dependencies::value_markers::ValueMarkers;
use stern4rust::rules::grout_rule_set::GroutRuleSet;
use stern4rust::settings::config::Config;
use stern4rust::traits::rule_set::RuleSet;

fn names_of(config: &Config) -> Vec<&'static str> {
    rule_set()
        .rules(config)
        .iter()
        .map(|rule| rule.name())
        .collect()
}

fn rule_set() -> GroutRuleSet {
    GroutRuleSet::new(
        DependencyHolders::default(),
        NameReaders::default(),
        ValueMarkers::default(),
    )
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

// the design of a workspace alone, in report order: every rule the tool has, configured or not.
#[test]
fn rules_hold_every_grout4rust_rule_in_report_order() {
    // Arrange & Act
    let names = names_of(&Config::default());

    // Assert
    assert_eq!(
        names,
        [
            "readable-source",
            "constructor-injection",
            "immutable-returns",
            "implemented-in-one-file",
            "injected-dependencies",
            "injected-time",
            "owned-functions",
            "pure-traits",
            "record-home",
            "records-and-objects",
            "returned-mutations",
            "single-implemented-type",
            "typed-errors",
        ]
    );
}
