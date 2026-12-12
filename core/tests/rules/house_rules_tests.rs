// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

// stern4rust as a tool over the engine: its names, its fixers, what it works
// out from the workspace, and what a run must have before it starts.

use stern4rust::rewriter_registry::RewriterRegistry;
use stern4rust::rules::house_rules::HouseRules;
use stern4rust::settings::config::Config;
use stern4rust::settings::rule_selection::RuleSelection;
use stern4rust::source_file::SourceFile;
use stern4rust::traits::tool::Tool;

const EDITOR: &str =
    "pub struct Editor;\n\nimpl Editor {\n    pub fn show(&self, value: impl Numeric) {}\n}\n";

fn injection_offences(config: &Config) -> usize {
    let files = [SourceFile::new("src/editor.rs", EDITOR)];
    HouseRules::new()
        .rule_set(&files, config)
        .rules(config)
        .iter()
        .filter(|rule| rule.name() == "constructor-injection")
        .map(|rule| rule.check_workspace(&files).len())
        .sum()
}

fn naming_the_header_rule() -> Config {
    Config {
        selection: RuleSelection::new(vec![String::from("header")], Vec::new()),
        ..Config::default()
    }
}

#[test]
fn baseline_file_is_the_one_a_run_discovers_beside_the_manifest() {
    // Arrange & Act
    let file = HouseRules::new().baseline_file();

    // Assert
    assert_eq!(file, "stern4rust-baseline.json");
}

#[test]
fn config_file_is_the_one_a_run_reads_beside_the_manifest() {
    // Arrange & Act
    let file = HouseRules::new().config_file();

    // Assert
    assert_eq!(file, "stern4rust.toml");
}

#[test]
fn name_is_the_one_every_report_and_failure_carries() {
    // Arrange & Act
    let name = HouseRules::new().name();

    // Assert
    assert_eq!(name, "stern4rust");
}

#[test]
fn rewriters_reorder_an_impl_where_ordered_impl_functions_applies() {
    // Arrange
    let file = SourceFile::new(
        "src/store.rs",
        "impl Store {\n    fn b() {}\n\n    fn a() {}\n}\n",
    );

    // Act
    let rewritten = RewriterRegistry::new(HouseRules::new().rewriters())
        .rewrite(&file, &["ordered-impl-functions"]);

    // Assert
    assert_eq!(
        rewritten.as_deref(),
        Some("impl Store {\n    fn a() {}\n\n    fn b() {}\n}\n")
    );
}

#[test]
fn rewriters_repair_a_test_file_where_test_file_structure_applies() {
    // Arrange
    let file = SourceFile::new(
        "tests/widget_tests.rs",
        "#[test]\nfn zeta() {}\n\n#[test]\nfn alpha() {}\n",
    );

    // Act
    let rewritten = RewriterRegistry::new(HouseRules::new().rewriters())
        .rewrite(&file, &["test-file-structure"]);

    // Assert
    assert_eq!(
        rewritten.as_deref(),
        Some("#[test]\nfn alpha() {}\n\n#[test]\nfn zeta() {}\n")
    );
} // A trait the workspace does not declare is a part until the configuration

// names it as data, and then it is data: the rule set reads the configuration's
// data traits when it works the markers out.
#[test]
fn rule_set_with_data_traits_in_the_configuration_takes_them_as_data() {
    // Arrange
    let config = Config {
        data_traits: vec![String::from("Numeric")],
        ..Config::default()
    };

    // Act
    let offences = injection_offences(&config);

    // Assert
    assert_eq!(offences, 0);
}

#[test]
fn rule_set_without_data_traits_takes_an_undeclared_trait_as_a_part() {
    // Arrange
    let config = Config::default();

    // Act
    let offences = injection_offences(&config);

    // Assert
    assert_eq!(offences, 1);
}

#[test]
fn validate_with_the_header_rule_named_and_a_header_passes() {
    // Arrange
    let config = Config {
        expected_header: vec![String::from("// H")],
        ..naming_the_header_rule()
    };

    // Act
    let result = HouseRules::new().validate(&config);

    // Assert
    assert!(result.is_ok());
}

#[test]
fn validate_with_the_header_rule_named_and_no_header_fails() {
    // Arrange
    let config = naming_the_header_rule();

    // Act
    let failure = HouseRules::new()
        .validate(&config)
        .expect_err("no header file");

    // Assert
    assert_eq!(
        failure.to_string(),
        "--rule header needs --header-file, otherwise the run would apply no rules at all"
    );
}
