// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

// A source file has one subject: at most one type that carries behaviour.
//
// Plain data declarations are not subjects, so a file may hold as many structs
// and enums without impl blocks as its subject needs. What it may not hold is a
// second type with an impl block, because then the file has two things to be
// named after and its name can only describe one of them.
//
// The subject is the implemented type the file is named after, and every other
// one is reported, so the offence names the type to move rather than complaining
// that the file has too many. A file with no type named for it takes the first.

use grout4rust_rules::rules::single_implemented_type_rule::SingleImplementedTypeRule;
use stern4rust::reporting::offence::Offence;
use stern4rust::rule::Rule;
use stern4rust::source::source_file::SourceFile;

const HEADER: &str = "// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>\n\
                      // Licensed under the MIT License\n\
                      // SPDX-License-Identifier: MIT\n";
const RULE: &str = "single-implemented-type";

fn check(path: &str, body: &str) -> Vec<Offence> {
    SingleImplementedTypeRule::new().check(&SourceFile::new(path, &format!("{HEADER}\n{body}")))
}

// The subject is the type the file is named after, wherever it sits in the file.
// Taking the first implemented type instead blames the subject when a companion
// comes before it: etheram-ibft-embassy's `wire_client_request.rs` declares
// `WireTransaction` with its impl blocks above `WireClientRequest`, and the
// correction to make is moving `WireTransaction` out, not the file's own enum.
#[test]
fn check_a_file_named_after_its_second_implemented_type_reports_the_first() {
    // Arrange & Act
    let offences = check(
        "src/wire_client_request.rs",
        "pub struct WireTransaction;\nimpl WireTransaction { fn run(&self) {} }\n\npub enum WireClientRequest {\n    One,\n}\nimpl WireClientRequest { fn run(&self) {} }\n",
    );

    // Assert
    assert_eq!(offences.len(), 1, "got {offences:?}");
    assert_eq!(offences[0].subject(), Some("WireTransaction"));
    assert_eq!(
        offences[0].description(),
        "`WireTransaction` is a second type with an impl block; this file's subject is already `WireClientRequest`"
    );
    assert_eq!(
        offences[0].correction(),
        "move `WireTransaction` and its impl blocks into wire_transaction.rs"
    );
}

// "Named after" is what named-subject means by it: the file's stem may be the
// last words of the type's name, the rest supplied by where the file sits.
// `listener.rs` is named after `UdpListener`, so `Backoff` above it is the type
// to move, as it would be in `udp_listener.rs`.
#[test]
fn check_a_file_named_after_the_last_words_of_its_second_implemented_type_reports_the_first() {
    // Arrange & Act
    let offences = check(
        "src/listener.rs",
        "pub struct Backoff;\nimpl Backoff { fn run(&self) {} }\n\npub struct UdpListener;\nimpl UdpListener { fn run(&self) {} }\n",
    );

    // Assert
    assert_eq!(offences.len(), 1, "got {offences:?}");
    assert_eq!(offences[0].subject(), Some("Backoff"));
    assert_eq!(
        offences[0].description(),
        "`Backoff` is a second type with an impl block; this file's subject is already `UdpListener`"
    );
    assert_eq!(
        offences[0].correction(),
        "move `Backoff` and its impl blocks into backoff.rs"
    );
}

// Data has no behaviour to be the subject of.
#[test]
fn check_a_file_of_plain_data_declarations_reports_nothing() {
    // Arrange & Act
    let offences = check(
        "src/types.rs",
        "pub struct Request;\npub struct Response;\npub enum Kind {\n    One,\n}\n",
    );

    // Assert
    assert!(offences.is_empty(), "expected none, got {offences:?}");
}

#[test]
fn check_a_file_that_does_not_parse_reports_nothing() {
    // Arrange & Act
    let offences = check("src/subject.rs", "struct Broken {\n");

    // Assert
    assert!(offences.is_empty(), "expected none, got {offences:?}");
}

#[test]
fn check_a_file_with_one_implemented_type_reports_nothing() {
    // Arrange & Act
    let offences = check(
        "src/widget.rs",
        "pub struct Widget;\n\nimpl Widget {\n    pub fn new() {}\n}\n",
    );

    // Assert
    assert!(offences.is_empty(), "expected none, got {offences:?}");
}

// The subject may be accompanied by all the data it needs.
#[test]
fn check_a_file_with_one_subject_and_plain_data_reports_nothing() {
    // Arrange & Act
    let offences = check(
        "src/widget.rs",
        "pub struct Options;\npub struct Widget;\n\nimpl Widget { fn run(&self) {} }\n",
    );

    // Assert
    assert!(offences.is_empty(), "expected none, got {offences:?}");
}

#[test]
fn check_a_file_with_two_implemented_types_reports_the_second() {
    // Arrange & Act
    let offences = check(
        "src/report_printer.rs",
        "pub struct ReportPrinter;\nimpl ReportPrinter { fn run(&self) {} }\n\nstruct ColumnWidths;\nimpl ColumnWidths { fn run(&self) {} }\n",
    );

    // Assert
    assert_eq!(offences.len(), 1);
    assert_eq!(offences[0].rule(), RULE);
    assert!(
        offences[0].description().contains("ColumnWidths"),
        "got {}",
        offences[0].description()
    );
    assert!(
        offences[0].correction().contains("column_widths.rs"),
        "got {}",
        offences[0].correction()
    );
}

// An enum carrying behaviour is a subject exactly as a struct is.
#[test]
fn check_a_file_with_two_subjects_one_of_them_an_enum_reports_the_second() {
    // Arrange & Act
    let offences = check(
        "src/subject.rs",
        "pub struct A;\nimpl A { fn run(&self) {} }\n\npub enum B {\n    One,\n}\nimpl B { fn run(&self) {} }\n",
    );

    // Assert
    assert_eq!(offences.len(), 1);
    assert!(offences[0].description().contains("B"));
}

// A record that prints itself is still plain data beside the file's subject,
// where record-home puts a record with one consumer (amended 2026-10-25).
#[test]
fn check_a_record_with_a_value_trait_impl_beside_the_subject_reports_nothing() {
    // Arrange & Act
    let offences = check(
        "src/parser.rs",
        "pub struct Parser;\nimpl Parser {\n    pub fn run(&self) {}\n}\n\nstruct Token {\n    pub text: String,\n}\n\nimpl Display for Token {\n    fn fmt(&self, f: &mut Formatter) -> Result {\n        write!(f, \"{}\", self.text)\n    }\n}\n",
    );

    // Assert
    assert!(offences.is_empty(), "{offences:?}");
}

// Tests have their own shape, and a test file legitimately holds several fakes
// that each carry an impl block.
#[test]
fn check_a_test_file_reports_nothing() {
    // Arrange & Act
    let offences = check(
        "tests/subject_tests.rs",
        "struct FakeOne;\nimpl FakeOne { fn run(&self) {} }\n\nstruct FakeTwo;\nimpl FakeTwo { fn run(&self) {} }\n",
    );

    // Assert
    assert!(offences.is_empty(), "expected none, got {offences:?}");
}

#[test]
fn check_reports_every_type_after_the_first() {
    // Arrange & Act
    let offences = check(
        "src/subject.rs",
        "pub struct A;\nimpl A { fn run(&self) {} }\n\npub struct B;\nimpl B { fn run(&self) {} }\n\npub struct C;\nimpl C { fn run(&self) {} }\n",
    );

    // Assert
    assert_eq!(offences.len(), 2);
    assert!(offences[0].description().contains("B"));
    assert!(offences[1].description().contains("C"));
}

#[test]
fn is_configured_for_a_rule_that_needs_nothing_returns_true() {
    // Arrange & Act
    let configured = SingleImplementedTypeRule::new().is_configured();

    // Assert
    assert!(configured);
}

#[test]
fn name_is_the_kebab_case_rule_name_used_in_the_report() {
    // Arrange & Act
    let name = SingleImplementedTypeRule::new().name();

    // Assert
    assert_eq!(name, RULE);
}

// A rule that is always configured has nothing to ask for, and says so rather
// than inventing a requirement it does not have.
#[test]
fn requirement_of_a_rule_that_needs_nothing_is_none() {
    // Arrange & Act
    let requirement = SingleImplementedTypeRule::new().requirement();

    // Assert
    assert!(requirement.is_none());
}
