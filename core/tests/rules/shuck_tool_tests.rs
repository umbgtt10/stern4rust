// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

// shuck4rust as a tool over the engine: its names and files, the settings only it
// reads, its fixers, what it works out from the workspace, and what a run must
// have before it starts.

use stern4rust::rewriter_registry::RewriterRegistry;
use stern4rust::rules::shuck_tool::ShuckTool;
use stern4rust::settings::config::Config;
use stern4rust::settings::setting::Setting;
use stern4rust::source_file::SourceFile;
use stern4rust::traits::tool::Tool;

#[test]
fn baseline_file_is_the_one_a_run_discovers_beside_the_manifest() {
    // Arrange & Act
    let file = ShuckTool::new("0.0.0").baseline_file();

    // Assert
    assert_eq!(file, "shuck4rust-baseline.json");
}

#[test]
fn config_file_is_the_one_a_run_reads_beside_the_manifest() {
    // Arrange & Act
    let file = ShuckTool::new("0.0.0").config_file();

    // Assert
    assert_eq!(file, "shuck4rust.toml");
}

#[test]
fn name_is_the_one_every_report_and_failure_carries() {
    // Arrange & Act
    let name = ShuckTool::new("0.0.0").name();

    // Assert
    assert_eq!(name, "shuck4rust");
}

#[test]
fn rewriters_repair_a_test_file_where_test_file_structure_applies() {
    // Arrange
    let file = SourceFile::new(
        "tests/widget_tests.rs",
        "#[test]\nfn zeta() {}\n\n#[test]\nfn alpha() {}\n",
    );

    // Act
    let rewritten = RewriterRegistry::new(ShuckTool::new("0.0.0").rewriters())
        .rewrite(&file, &["test-file-structure"]);

    // Assert
    assert_eq!(
        rewritten.as_deref(),
        Some("#[test]\nfn alpha() {}\n\n#[test]\nfn zeta() {}\n")
    );
}

#[test]
fn rule_set_holds_its_rules_whatever_the_workspace() {
    // Arrange
    let files = [SourceFile::new("src/lib.rs", "pub fn f() {}\n")];

    // Act
    let rules = ShuckTool::new("0.0.0")
        .rule_set(&files, &Config::default())
        .rules(&Config::default());

    // Assert
    assert_eq!(rules.len(), 8);
}

#[test]
fn settings_are_the_ones_only_shuck4rust_reads() {
    // Arrange & Act
    let settings = ShuckTool::new("0.0.0").settings();

    // Assert
    assert_eq!(settings, Vec::<Setting>::new());
}

#[test]
fn validate_of_any_configuration_passes() {
    // Arrange
    let config = Config::default();

    // Act
    let result = ShuckTool::new("0.0.0").validate(&config);

    // Assert
    assert!(result.is_ok());
}

#[test]
fn version_is_the_one_its_command_gives_it() {
    // Arrange & Act
    let version = ShuckTool::new("0.1.1").version();

    // Assert
    assert_eq!(version, "0.1.1");
}
