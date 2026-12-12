// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

// stern4rust's rules, built for one configuration.

use stern4rust::finding::model::name_readers::NameReaders;
use stern4rust::rules::stern_rule_set::SternRuleSet;
use stern4rust::settings::config::Config;
use stern4rust::traits::rule_set::RuleSet;

fn names_of(config: &Config) -> Vec<&'static str> {
    rule_set()
        .rules(config)
        .iter()
        .map(|rule| rule.name())
        .collect()
}

fn rule_set() -> SternRuleSet {
    SternRuleSet::new(NameReaders::default())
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

// the shape and the style of a workspace alone, in report order: every rule the tool has, configured or not.
#[test]
fn rules_hold_every_stern4rust_rule_in_report_order() {
    // Arrange & Act
    let names = names_of(&Config::default());

    // Assert
    assert_eq!(
        names,
        [
            "readable-source",
            "declared-by-name",
            "directory-file-count",
            "directory-subfolder-count",
            "distinct-dev-dependencies",
            "distinct-tuple-elements",
            "imported-paths",
            "leading-constants",
            "module-registry",
            "named-subject",
            "ordered-impl-functions",
            "ordered-imports",
            "paired-test-file",
            "registry-completeness",
            "shared-constants",
            "spdx-matches-manifest",
            "test-file-name-postfix",
            "test-free-source",
            "tests-layout",
            "workspace-dependencies",
            "header",
        ]
    );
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
