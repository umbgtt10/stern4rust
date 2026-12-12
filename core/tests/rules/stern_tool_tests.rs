// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

// stern4rust as a tool over the engine: its names and files, the settings only it
// reads, its fixers, what it works out from the workspace, and what a run must
// have before it starts.

use stern4rust::rewriter_registry::RewriterRegistry;
use stern4rust::rules::stern_tool::SternTool;
use stern4rust::settings::config::Config;
use stern4rust::settings::rule_selection::RuleSelection;
use stern4rust::settings::setting::Setting;
use stern4rust::source_file::SourceFile;
use stern4rust::traits::tool::Tool;

fn naming_the_header_rule() -> Config {
    Config {
        selection: RuleSelection::new(vec![String::from("header")], Vec::new()),
        ..Config::default()
    }
}

#[test]
fn baseline_file_is_the_one_a_run_discovers_beside_the_manifest() {
    // Arrange & Act
    let file = SternTool::new("0.0.0").baseline_file();

    // Assert
    assert_eq!(file, "stern4rust-baseline.json");
}

#[test]
fn config_file_is_the_one_a_run_reads_beside_the_manifest() {
    // Arrange & Act
    let file = SternTool::new("0.0.0").config_file();

    // Assert
    assert_eq!(file, "stern4rust.toml");
}

#[test]
fn name_is_the_one_every_report_and_failure_carries() {
    // Arrange & Act
    let name = SternTool::new("0.0.0").name();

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
    let rewritten = RewriterRegistry::new(SternTool::new("0.0.0").rewriters())
        .rewrite(&file, &["ordered-impl-functions"]);

    // Assert
    assert_eq!(
        rewritten.as_deref(),
        Some("impl Store {\n    fn a() {}\n\n    fn b() {}\n}\n")
    );
}

// The names each file reads, worked out over every member it is given: a
// constant read in two files is shared, and sits where it belongs.
#[test]
fn rule_set_reads_the_names_every_member_reads() {
    // Arrange
    let files = [
        SourceFile::new("alpha/src/limits.rs", "pub const LIMIT: u8 = 1;\n"),
        SourceFile::new("alpha/src/a.rs", "fn a() -> u8 {\n    LIMIT\n}\n"),
        SourceFile::new("beta/src/b.rs", "fn b() -> u8 {\n    LIMIT\n}\n"),
    ];
    let config = Config {
        package_root: String::from("alpha"),
        selection: RuleSelection::new(vec![String::from("shared-constants")], Vec::new()),
        ..Config::default()
    };
    let limits = SourceFile::new("src/limits.rs", "pub const LIMIT: u8 = 1;\n");

    // Act
    let offences: usize = SternTool::new("0.0.0")
        .rule_set(&files, &config)
        .rules(&config)
        .iter()
        .filter(|rule| rule.name() == "shared-constants")
        .map(|rule| rule.check(&limits).len())
        .sum();

    // Assert
    assert_eq!(offences, 0);
}

#[test]
fn settings_are_the_ones_only_stern4rust_reads() {
    // Arrange & Act
    let settings = SternTool::new("0.0.0").settings();

    // Assert
    assert_eq!(
        settings,
        vec![
            Setting::HeaderFile,
            Setting::MaxFilesPerDirectory,
            Setting::MaxSubfoldersPerDirectory
        ]
    );
}

#[test]
fn validate_with_the_header_rule_named_and_a_header_passes() {
    // Arrange
    let config = Config {
        expected_header: vec![String::from("// H")],
        ..naming_the_header_rule()
    };

    // Act
    let result = SternTool::new("0.0.0").validate(&config);

    // Assert
    assert!(result.is_ok());
}

#[test]
fn validate_with_the_header_rule_named_and_no_header_fails() {
    // Arrange
    let config = naming_the_header_rule();

    // Act
    let failure = SternTool::new("0.0.0")
        .validate(&config)
        .expect_err("no header file");

    // Assert
    assert_eq!(
        failure.to_string(),
        "--rule header needs --header-file, otherwise the run would apply no rules at all"
    );
}

#[test]
fn version_is_the_one_its_command_gives_it() {
    // Arrange & Act
    let version = SternTool::new("0.1.1").version();

    // Assert
    assert_eq!(version, "0.1.1");
}
