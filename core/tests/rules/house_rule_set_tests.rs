// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

// Every house rule, built for one configuration.

use stern4rust::finding::model::name_readers::NameReaders;
use stern4rust::finding::parsing::dependencies::dependency_holders::DependencyHolders;
use stern4rust::finding::parsing::dependencies::value_markers::ValueMarkers;
use stern4rust::rules::house_rule_set::HouseRuleSet;
use stern4rust::settings::config::Config;
use stern4rust::traits::rule_set::RuleSet;

fn rule_set() -> HouseRuleSet {
    HouseRuleSet::new(
        NameReaders::default(),
        ValueMarkers::default(),
        DependencyHolders::default(),
    )
}

// readable-source first: its failure explains every other rule's silence on
// the same file.
#[test]
fn rules_begin_with_readable_source() {
    // Arrange & Act
    let rules = rule_set().rules(&Config::default());

    // Assert
    assert_eq!(
        rules.first().map(|rule| rule.name()),
        Some("readable-source")
    );
}

#[test]
fn rules_hold_all_forty_house_rules() {
    // Arrange & Act
    let rules = rule_set().rules(&Config::default());

    // Assert
    assert_eq!(rules.len(), 40);
}

// Built without a header all the same, so that it can name itself, and
// unconfigured, so that the catalog leaves it out of a run.
#[test]
fn rules_without_a_header_hold_the_header_rule_unconfigured() {
    // Arrange & Act
    let rules = rule_set().rules(&Config::default());

    // Assert
    let header = rules
        .iter()
        .find(|rule| rule.name() == "header")
        .expect("the header rule");
    assert!(!header.is_configured());
}
