// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

// A function in an inherent impl is `pub` or private. `pub(crate)`, `pub(super)`,
// `pub(self)` and `pub(in ...)` are each reported at the method's name, with a
// correction read from the package: private where nothing outside its file
// calls it, `pub` with a test where something does, and the type's spread where
// its impl sits in more than one file. tests/ is exempt.

use shuck4rust_rules::rules::source::public_or_private_rule::PublicOrPrivateRule;
use stern4rust::reporting::offence::Offence;
use stern4rust::rule::Rule;
use stern4rust::source_file::SourceFile;

const ELECTION: &str = "pub struct RaftProtocol;\n\nimpl RaftProtocol {\n    pub(crate) fn election(&self, term: u64) -> u64 {\n        term\n    }\n}\n";
const RULE: &str = "public-or-private";

fn check_workspace(files: &[(&str, &str)]) -> Vec<Offence> {
    let files: Vec<SourceFile> = files
        .iter()
        .map(|(file, contents)| SourceFile::new(file, contents))
        .collect();
    PublicOrPrivateRule::new().check_workspace(&files)
}

// This rule answers the tree question only, and says so rather than inheriting
// a silence nobody chose.
#[test]
fn check_of_a_file_reports_nothing() {
    // Arrange
    let file = SourceFile::new("src/raft.rs", ELECTION);

    // Act
    let offences = PublicOrPrivateRule::new().check(&file);

    // Assert
    assert!(offences.is_empty(), "expected none, got {offences:?}");
}

#[test]
fn check_workspace_matches_a_call_on_its_arity_too() {
    // Arrange & Act
    let offences = check_workspace(&[
        ("src/raft.rs", ELECTION),
        (
            "src/router.rs",
            "pub fn route(protocol: &RaftProtocol) {\n    protocol.election();\n}\n",
        ),
    ]);

    // Assert
    assert_eq!(offences[0].correction(), "make it private: `fn`");
}

#[test]
fn check_workspace_of_a_file_that_does_not_parse_reports_nothing() {
    // Arrange & Act
    let offences = check_workspace(&[(
        "src/broken.rs",
        "impl RaftProtocol {\n    pub(crate) fn election(\n",
    )]);

    // Assert
    assert!(offences.is_empty(), "expected none, got {offences:?}");
}

#[test]
fn check_workspace_of_a_method_called_from_another_file_offers_pub_and_a_test() {
    // Arrange & Act
    let offences = check_workspace(&[
        ("src/raft.rs", ELECTION),
        (
            "src/router.rs",
            "pub fn route(protocol: &RaftProtocol) -> u64 {\n    protocol.election(3)\n}\n",
        ),
    ]);

    // Assert
    assert_eq!(
        offences[0].correction(),
        "make it `pub` and give it a test, or move the caller's need behind the type's public \
         contract"
    );
}

#[test]
fn check_workspace_of_a_method_called_only_in_its_own_file_offers_private() {
    // Arrange & Act
    let offences = check_workspace(&[(
        "src/raft.rs",
        "pub struct RaftProtocol;\n\nimpl RaftProtocol {\n    pub(crate) fn election(&self, term: u64) -> u64 {\n        term\n    }\n\n    \
         pub fn step(&self) -> u64 {\n        self.election(1)\n    }\n}\n",
    )]);

    // Assert
    assert_eq!(offences.len(), 1);
    assert_eq!(offences[0].correction(), "make it private: `fn`");
}

#[test]
fn check_workspace_of_a_method_in_a_spread_impl_names_implemented_in_one_file() {
    // Arrange & Act
    let offences = check_workspace(&[
        ("src/raft.rs", ELECTION),
        (
            "src/raft_timers.rs",
            "impl RaftProtocol {\n    pub fn tick(&self) -> u64 {\n        self.election(1)\n    }\n}\n",
        ),
    ]);

    // Assert
    assert_eq!(
        offences[0].correction(),
        "implement `RaftProtocol` in one file, as `implemented-in-one-file` asks: the restriction \
         serves its spread over 2 files"
    );
}

#[test]
fn check_workspace_of_a_pub_crate_method_reports_it_at_its_name() {
    // Arrange & Act
    let offences = check_workspace(&[("src/raft.rs", ELECTION)]);

    // Assert
    assert_eq!(offences.len(), 1);
    assert_eq!(offences[0].rule(), RULE);
    assert_eq!(offences[0].file(), "src/raft.rs");
    assert_eq!(offences[0].line(), 4);
    assert_eq!(offences[0].subject(), Some("election"));
    assert_eq!(
        offences[0].description(),
        "`election` is `pub(crate)` in `impl RaftProtocol`; a method is `pub` or private"
    );
}

// `pub(self)` already means private, whatever calls it.
#[test]
fn check_workspace_of_a_pub_self_method_offers_private() {
    // Arrange & Act
    let offences = check_workspace(&[(
        "src/raft.rs",
        "pub struct RaftProtocol;\n\nimpl RaftProtocol {\n    pub(self) fn election(&self) {}\n}\n",
    )]);

    // Assert
    assert_eq!(offences[0].correction(), "make it private: `fn`");
}

#[test]
fn check_workspace_of_a_restricted_associated_constant_names_its_impl() {
    // Arrange & Act
    let offences = check_workspace(&[(
        "src/store.rs",
        "impl Store {\n    pub(crate) const LIMIT: u64 = 1;\n}\n",
    )]);

    // Assert
    assert_eq!(offences.len(), 1);
    assert_eq!(offences[0].line(), 2);
    assert_eq!(
        offences[0].description(),
        "`LIMIT` is `pub(crate)` in `impl Store`; an associated constant is `pub` or private"
    );
}

#[test]
fn check_workspace_of_a_restricted_import_offers_importing_it_from_its_home() {
    // Arrange & Act
    let offences = check_workspace(&[("src/words.rs", "pub(crate) use crate::store::Store;\n")]);

    // Assert
    assert_eq!(offences.len(), 1);
    assert_eq!(
        offences[0].description(),
        "`crate::store::Store` is `pub(crate)`; an import is `pub` or private"
    );
    assert_eq!(
        offences[0].correction(),
        "make it private, and have each file that needs it import it from where it is declared"
    );
}

#[test]
fn check_workspace_of_a_restricted_item_another_file_names_offers_pub_and_tests() {
    // Arrange & Act
    let offences = check_workspace(&[
        ("src/words.rs", "pub(crate) struct Words;\n"),
        (
            "src/store.rs",
            "use crate::words::Words;\n\npub struct Store {\n    words: Words,\n}\n",
        ),
    ]);

    // Assert
    assert_eq!(offences.len(), 1);
    assert_eq!(offences[0].file(), "src/words.rs");
    assert_eq!(offences[0].line(), 1);
    assert_eq!(offences[0].rule(), RULE);
    assert_eq!(
        offences[0].description(),
        "`Words` is `pub(crate)`; a struct is `pub` or private"
    );
    assert_eq!(
        offences[0].correction(),
        "make it `pub` and give it tests, or move the code that needs it into its file"
    );
}

#[test]
fn check_workspace_of_a_restricted_item_named_only_in_its_own_file_or_in_tests_offers_private() {
    // Arrange & Act
    let offences = check_workspace(&[
        (
            "src/words.rs",
            "pub(crate) trait Hiding {}\n\npub struct Words;\n\nimpl Hiding for Words {}\n",
        ),
        ("tests/words_tests.rs", "use probe::words::Hiding;\n"),
    ]);

    // Assert
    assert_eq!(offences.len(), 1);
    assert_eq!(
        offences[0].correction(),
        "make it private: drop `pub(crate)`"
    );
}

#[test]
fn check_workspace_of_a_restricted_pub_self_item_offers_private() {
    // Arrange & Act
    let offences = check_workspace(&[
        ("src/words.rs", "pub(self) struct Words;\n"),
        ("src/store.rs", "pub struct Words;\n"),
    ]);

    // Assert
    assert_eq!(offences.len(), 1);
    assert_eq!(
        offences[0].correction(),
        "make it private: drop `pub(self)`"
    );
}

#[test]
fn check_workspace_of_pub_and_private_methods_reports_nothing() {
    // Arrange & Act
    let offences = check_workspace(&[(
        "src/store.rs",
        "pub struct Store;\n\nimpl Store {\n    pub fn len(&self) -> usize {\n        self.count()\n    }\n\n    \
         fn count(&self) -> usize {\n        0\n    }\n}\n",
    )]);

    // Assert
    assert!(offences.is_empty(), "expected none, got {offences:?}");
}

#[test]
fn check_workspace_of_restricted_items_another_rule_judges_reports_nothing() {
    // Arrange & Act
    let offences = check_workspace(&[
        ("src/lib.rs", "pub(crate) mod words;\n"),
        ("src/store/mod.rs", "pub(crate) use crate::words::Words;\n"),
        (
            "src/words.rs",
            "pub(crate) const LIMIT: u64 = 1;\n\npub struct Words {\n    pub(crate) held: u64,\n}\n",
        ),
    ]);

    // Assert
    assert!(offences.is_empty(), "expected none, got {offences:?}");
}

#[test]
fn check_workspace_of_restricted_items_in_tests_reports_nothing() {
    // Arrange & Act
    let offences = check_workspace(&[("tests/support/words.rs", "pub(crate) struct Words;\n")]);

    // Assert
    assert!(offences.is_empty(), "expected none, got {offences:?}");
}

#[test]
fn check_workspace_of_restricted_methods_in_tests_reports_nothing() {
    // Arrange & Act
    let offences = check_workspace(&[(
        "tests/support/raft_fake.rs",
        "pub struct RaftFake;\n\nimpl RaftFake {\n    pub(crate) fn election(&self) {}\n}\n",
    )]);

    // Assert
    assert!(offences.is_empty(), "expected none, got {offences:?}");
}

#[test]
fn check_workspace_reports_a_file_s_methods_and_items_in_line_order() {
    // Arrange & Act
    let offences = check_workspace(&[(
        "src/words.rs",
        "pub(crate) struct Words;\n\nimpl Words {\n    pub(crate) fn held(&self) {}\n}\n\npub(crate) trait Hiding {}\n",
    )]);

    // Assert
    let lines: Vec<usize> = offences.iter().map(Offence::line).collect();
    assert_eq!(lines, [1, 4, 7]);
}

#[test]
fn check_workspace_reports_each_restricted_method() {
    // Arrange & Act
    let offences = check_workspace(&[(
        "src/store.rs",
        "pub struct Store;\n\nimpl Store {\n    pub(crate) fn grow(&self) {}\n\n    pub(super) fn shrink(&self) {}\n}\n",
    )]);

    // Assert
    let subjects: Vec<Option<&str>> = offences.iter().map(|offence| offence.subject()).collect();
    assert_eq!(subjects, vec![Some("grow"), Some("shrink")]);
}

#[test]
fn is_configured_for_a_rule_that_needs_nothing_returns_true() {
    // Arrange & Act
    let configured = PublicOrPrivateRule::new().is_configured();

    // Assert
    assert!(configured);
}

#[test]
fn name_is_the_kebab_case_rule_name_used_in_the_report() {
    // Arrange & Act
    let name = PublicOrPrivateRule::new().name();

    // Assert
    assert_eq!(name, RULE);
}

// A rule that is always configured has nothing to ask for, and says so rather
// than inventing a requirement it does not have.
#[test]
fn requirement_of_a_rule_that_needs_nothing_is_none() {
    // Arrange & Act
    let requirement = PublicOrPrivateRule::new().requirement();

    // Assert
    assert!(requirement.is_none());
}
