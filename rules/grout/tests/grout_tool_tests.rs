// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

// grout4rust as a tool over the engine: its names and files, the settings only it
// reads, its fixers, what it works out from the workspace, and what a run must
// have before it starts.

use grout4rust_rules::grout_tool::GroutTool;
use stern4rust::settings::config::Config;
use stern4rust::settings::setting::Setting;
use stern4rust::source_file::SourceFile;
use stern4rust::traits::tool::Tool;

const CONTEXT: &str = "pub struct Context<'a> {\n    pub verifier: &'a dyn Verifier,\n}\n";
const DOOR: &str = "pub struct Door;\n\nimpl Door {\n    pub fn judged(&self, context: &Context<'_>) -> bool {\n        context.verifier.verify()\n    }\n}\n";
const EDITOR: &str =
    "pub struct Editor;\n\nimpl Editor {\n    pub fn show(&self, value: impl Numeric) {}\n}\n";
const OFFER: &str = "pub struct Offer<P: PeerId> {\n    from: P,\n}\n\nimpl<P: PeerId> Offer<P> {\n    pub fn of(message: &Message<P>) -> Self {\n        Self { from: message.sender() }\n    }\n}\n";
const PEER_ID: &str = "pub trait PeerId: Copy + Eq {}\n";

// The subjects one rule reports in beta's file, the rules built over the
// workspace's files as a run builds them.
fn beta_subjects(rule: &str, workspace: &[SourceFile], beta: SourceFile) -> Vec<String> {
    let config = Config {
        package_root: String::from("beta"),
        ..Config::default()
    };
    let files = [beta];
    GroutTool::new("0.0.0")
        .rule_set(workspace, &config)
        .rules(&config)
        .iter()
        .filter(|candidate| candidate.name() == rule)
        .flat_map(|candidate| {
            let mut offences = candidate.check(&files[0]);
            offences.extend(candidate.check_workspace(&files));
            offences
        })
        .map(|offence| {
            offence
                .subject()
                .unwrap_or(offence.description())
                .to_string()
        })
        .collect()
}

fn injection_offences(config: &Config) -> usize {
    let files = [SourceFile::new("src/editor.rs", EDITOR)];
    GroutTool::new("0.0.0")
        .rule_set(&files, config)
        .rules(config)
        .iter()
        .filter(|rule| rule.name() == "constructor-injection")
        .map(|rule| rule.check_workspace(&files).len())
        .sum()
}

#[test]
fn baseline_file_is_the_one_a_run_discovers_beside_the_manifest() {
    // Arrange & Act
    let file = GroutTool::new("0.0.0").baseline_file();

    // Assert
    assert_eq!(file, "grout4rust-baseline.json");
}

#[test]
fn config_file_is_the_one_a_run_reads_beside_the_manifest() {
    // Arrange & Act
    let file = GroutTool::new("0.0.0").config_file();

    // Assert
    assert_eq!(file, "grout4rust.toml");
}

#[test]
fn name_is_the_one_every_report_and_failure_carries() {
    // Arrange & Act
    let name = GroutTool::new("0.0.0").name();

    // Assert
    assert_eq!(name, "grout4rust");
}

// Nothing it judges is mended mechanically.
#[test]
fn rewriters_are_none() {
    // Arrange & Act
    let rewriters = GroutTool::new("0.0.0").rewriters();

    // Assert
    assert!(rewriters.is_empty());
}

// A record alpha declares carries its dependency into beta all the same:
// beta's method taking it on each call breaks the rule.
#[test]
fn rule_set_reads_the_dependency_holders_another_member_declares() {
    // Arrange
    let workspace = [
        SourceFile::new("alpha/src/context.rs", CONTEXT),
        SourceFile::new("beta/src/door.rs", DOOR),
    ];

    // Act
    let subjects = beta_subjects(
        "constructor-injection",
        &workspace,
        SourceFile::new("src/door.rs", DOOR),
    );

    // Assert
    assert_eq!(subjects, ["Door::judged"]);
}

// A marker trait alpha declares bounds data in beta all the same: beta's
// constructor building a field of it breaks nothing.
#[test]
fn rule_set_reads_the_marker_traits_another_member_declares() {
    // Arrange
    let workspace = [
        SourceFile::new("alpha/src/peer_id.rs", PEER_ID),
        SourceFile::new("beta/src/offer.rs", OFFER),
    ];

    // Act
    let subjects = beta_subjects(
        "injected-dependencies",
        &workspace,
        SourceFile::new("src/offer.rs", OFFER),
    );

    // Assert
    assert!(subjects.is_empty(), "{subjects:?}");
}

// A trait the workspace does not declare is a part until the configuration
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

// Without the member that declares the record, nothing says it holds a
// dependency, and beta's method is not judged by it.
#[test]
fn rule_set_without_the_member_declaring_a_holder_does_not_see_it() {
    // Arrange
    let workspace = [SourceFile::new("beta/src/door.rs", DOOR)];

    // Act
    let subjects = beta_subjects(
        "constructor-injection",
        &workspace,
        SourceFile::new("src/door.rs", DOOR),
    );

    // Assert
    assert!(subjects.is_empty(), "{subjects:?}");
}

// Without the member that declares the marker, the field is a part its
// constructor builds, and the rule says so.
#[test]
fn rule_set_without_the_member_declaring_a_marker_takes_its_bound_as_a_part() {
    // Arrange
    let workspace = [SourceFile::new("beta/src/offer.rs", OFFER)];

    // Act
    let subjects = beta_subjects(
        "injected-dependencies",
        &workspace,
        SourceFile::new("src/offer.rs", OFFER),
    );

    // Assert
    assert_eq!(subjects.len(), 1, "{subjects:?}");
}

#[test]
fn settings_are_the_ones_only_grout4rust_reads() {
    // Arrange & Act
    let settings = GroutTool::new("0.0.0").settings();

    // Assert
    assert_eq!(settings, vec![Setting::DataTraits]);
}

#[test]
fn validate_of_any_configuration_passes() {
    // Arrange
    let config = Config::default();

    // Act
    let result = GroutTool::new("0.0.0").validate(&config);

    // Assert
    assert!(result.is_ok());
}

#[test]
fn version_is_the_one_its_command_gives_it() {
    // Arrange & Act
    let version = GroutTool::new("0.1.1").version();

    // Assert
    assert_eq!(version, "0.1.1");
}
