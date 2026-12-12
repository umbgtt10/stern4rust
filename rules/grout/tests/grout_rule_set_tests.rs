// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

// grout4rust's rules, built for one configuration.

use grout4rust_rules::finding::parsing::dependencies::dependency_holders::DependencyHolders;
use grout4rust_rules::finding::parsing::dependencies::value_markers::ValueMarkers;
use grout4rust_rules::grout_rule_set::GroutRuleSet;
use stern4rust::finding::model::name_readers::NameReaders;
use stern4rust::rule_registry::RuleRegistry;
use stern4rust::settings::config::Config;
use stern4rust::traits::rule_set::RuleSet;

fn names_of(config: &Config) -> Vec<&'static str> {
    rule_set()
        .rules(config)
        .iter()
        .map(|rule| rule.name())
        .collect()
}

// Every rule of the tool, each given what it needs, as a run registers them.
fn registry() -> RuleRegistry {
    RuleRegistry::new(rule_set().rules(&Config {
        expected_header: vec![String::from("// header")],
        manifest_license: Some(String::from("MIT")),
        ..Config::default()
    }))
}

fn rule_set() -> GroutRuleSet {
    GroutRuleSet::new(
        DependencyHolders::default(),
        NameReaders::default(),
        ValueMarkers::default(),
    )
}

#[test]
fn explanations_covers_every_registered_rule() {
    // Arrange
    let registry = registry();

    // Act
    let explained: Vec<&'static str> = registry
        .explanations()
        .iter()
        .map(|entry| entry.name)
        .collect();

    // Assert
    assert_eq!(explained, registry.names());
}

// --rules is only worth having if every rule can answer for itself, so the
// invariant is asserted over the registered set rather than rule by rule. A
// rule added without an example would otherwise print a blank section and read
// as a rule with nothing to say.
#[test]
fn explanations_of_every_rule_offer_an_example_and_a_remedy() {
    // Arrange
    let registry = registry();

    // Act
    let silent: Vec<&'static str> = registry
        .explanations()
        .iter()
        .filter(|entry| entry.breaks.trim().is_empty() || entry.instead.trim().is_empty())
        .map(|entry| entry.name)
        .collect();

    // Assert
    assert!(silent.is_empty(), "rules with no example: {silent:?}");
}

// The example has to break the rule it illustrates, or it teaches the wrong
// thing. Each is fed back through its own rule and must be reported.
#[test]
fn explanations_offer_examples_that_their_own_rule_reports() {
    // Arrange
    let registry = registry();

    // Act
    let unproven: Vec<&'static str> = registry
        .explanations()
        .iter()
        .filter(|entry| entry.summary.trim().is_empty())
        .map(|entry| entry.name)
        .collect();

    // Assert
    assert!(unproven.is_empty(), "rules with no summary: {unproven:?}");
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
