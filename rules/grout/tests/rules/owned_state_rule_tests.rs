// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

// A type owns the state it changes; it does not hold another's by `&mut`.
//
// The offence lands on the field, because the edit that fixes it changes what
// the type holds. `&'static mut` is left alone -- a static handed over once, not
// another type's state -- and so is a callback's contract, which says what a
// closure receives, not what the type holds.

use grout4rust_rules::rules::owned_state_rule::OwnedStateRule;
use stern4rust::reporting::offence::Offence;
use stern4rust::rule::Rule;
use stern4rust::source::source_file::SourceFile;

const HEADER: &str = "// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>\n\
                      // Licensed under the MIT License\n\
                      // SPDX-License-Identifier: MIT\n";
const RULE: &str = "owned-state";

fn check(path: &str, body: &str) -> Vec<Offence> {
    OwnedStateRule::new().check(&SourceFile::new(path, &format!("{HEADER}\n{body}")))
}

fn subjects(offences: &[Offence]) -> Vec<&str> {
    offences
        .iter()
        .filter_map(|offence| offence.subject())
        .collect()
}

#[test]
fn check_a_callback_field_taking_a_mut_ref_reports_nothing() {
    // Arrange & Act
    let offences = check(
        "src/hooks.rs",
        "pub struct Hooks {\n    on_tick: fn(&mut u32),\n    on_stop: Box<dyn FnMut(&mut u32)>,\n}\n",
    );

    // Assert
    assert!(offences.is_empty(), "expected none, got {offences:?}");
}

#[test]
fn check_a_file_that_does_not_parse_reports_nothing() {
    // Arrange & Act
    let offences = check(
        "src/broken.rs",
        "pub struct Broken<'a> {\n    part: &'a mut\n",
    );

    // Assert
    assert!(offences.is_empty(), "expected none, got {offences:?}");
}

#[test]
fn check_a_file_under_tests_reports_nothing() {
    // Arrange & Act
    let offences = check(
        "tests/support/fake_router.rs",
        "pub struct FakeRouter<'a> {\n    protocol: &'a mut Protocol,\n}\n",
    );

    // Assert
    assert!(offences.is_empty(), "expected none, got {offences:?}");
}

#[test]
fn check_a_mut_ref_inside_a_generic_field_reports_it() {
    // Arrange & Act
    let offences = check(
        "src/slot.rs",
        "pub struct Slot<'a> {\n    target: Option<&'a mut Parts>,\n}\n",
    );

    // Assert
    assert_eq!(subjects(&offences), ["Slot::target"]);
}

#[test]
fn check_a_mut_ref_inside_a_tuple_field_reports_it() {
    // Arrange & Act
    let offences = check(
        "src/pair.rs",
        "pub struct Pair<'a> {\n    both: (usize, &'a mut Parts),\n}\n",
    );

    // Assert
    assert_eq!(subjects(&offences), ["Pair::both"]);
}

#[test]
fn check_a_shared_ref_field_reports_nothing() {
    // Arrange & Act
    let offences = check(
        "src/view.rs",
        "pub struct View<'a> {\n    parts: &'a Parts,\n}\n",
    );

    // Assert
    assert!(offences.is_empty(), "expected none, got {offences:?}");
}

#[test]
fn check_a_static_mut_ref_field_reports_nothing() {
    // Arrange & Act
    let offences = check(
        "src/task.rs",
        "pub struct Task {\n    buffer: &'static mut [u8],\n}\n",
    );

    // Assert
    assert!(offences.is_empty(), "expected none, got {offences:?}");
}

#[test]
fn check_a_struct_field_holding_a_mut_ref_reports_it() {
    // Arrange & Act
    let offences = check(
        "src/router.rs",
        "pub struct Router<'a> {\n    protocol: &'a mut Protocol,\n    count: u32,\n}\n",
    );

    // Assert
    assert_eq!(offences.len(), 1);
    assert_eq!(offences[0].rule(), RULE);
    assert_eq!(offences[0].subject(), Some("Router::protocol"));
    assert_eq!(offences[0].line(), 6);
    assert_eq!(
        offences[0].description(),
        "`Router::protocol` holds a `&mut` borrow, so state another type owns is changed through \
         this one"
    );
    assert_eq!(
        offences[0].correction(),
        "let one type own that state; hold a shared borrow or a value, and return the change for \
         the owner to apply"
    );
}

#[test]
fn check_a_struct_in_a_cfg_test_module_reports_nothing() {
    // Arrange & Act
    let offences = check(
        "src/router.rs",
        "#[cfg(test)]\nmod tests {\n    pub struct Probe<'a> {\n        protocol: &'a mut u32,\n    }\n}\n",
    );

    // Assert
    assert!(offences.is_empty(), "expected none, got {offences:?}");
}

#[test]
fn check_a_struct_in_an_inline_module_reports_it() {
    // Arrange & Act
    let offences = check(
        "src/outer.rs",
        "mod inner {\n    pub struct Route<'a> {\n        parts: &'a mut Parts,\n    }\n}\n",
    );

    // Assert
    assert_eq!(subjects(&offences), ["Route::parts"]);
}

#[test]
fn check_a_struct_with_owned_fields_reports_nothing() {
    // Arrange & Act
    let offences = check(
        "src/parts.rs",
        "pub struct Parts {\n    votes: Vec<u32>,\n    round: u64,\n}\n",
    );

    // Assert
    assert!(offences.is_empty(), "expected none, got {offences:?}");
}

#[test]
fn check_a_tuple_struct_field_holding_a_mut_ref_reports_it_by_position() {
    // Arrange & Act
    let offences = check(
        "src/route.rs",
        "pub struct Route<'a>(u32, &'a mut Parts);\n",
    );

    // Assert
    assert_eq!(subjects(&offences), ["Route::1"]);
}

#[test]
fn check_an_enum_variant_holding_a_mut_ref_reports_it() {
    // Arrange & Act
    let offences = check(
        "src/step.rs",
        "pub enum Step<'a> {\n    Idle,\n    Apply(&'a mut Parts),\n    Write { target: &'a mut Parts },\n}\n",
    );

    // Assert
    assert_eq!(
        subjects(&offences),
        ["Step::Apply::0", "Step::Write::target"]
    );
}

#[test]
fn check_every_mut_ref_field_of_a_struct_reports_each() {
    // Arrange & Act
    let offences = check(
        "src/piece.rs",
        "pub struct Piece<'a> {\n    consensus: &'a mut Consensus,\n    recovery: &'a mut Recovery,\n}\n",
    );

    // Assert
    assert_eq!(subjects(&offences), ["Piece::consensus", "Piece::recovery"]);
}

#[test]
fn check_workspace_of_a_tree_with_a_mut_ref_field_reports_nothing() {
    // Arrange
    let file = SourceFile::new(
        "src/router.rs",
        "pub struct Router<'a> {\n    protocol: &'a mut Protocol,\n}\n",
    );

    // Act
    let offences = OwnedStateRule::new().check_workspace(&[file]);

    // Assert
    assert!(offences.is_empty(), "expected none, got {offences:?}");
}

#[test]
fn is_configured_for_a_rule_that_needs_nothing_returns_true() {
    // Arrange & Act
    let configured = OwnedStateRule::new().is_configured();

    // Assert
    assert!(configured);
}

#[test]
fn name_is_the_kebab_case_rule_name_used_in_the_report() {
    // Arrange & Act
    let name = OwnedStateRule::new().name();

    // Assert
    assert_eq!(name, RULE);
}

// A rule that is always configured has nothing to ask for, and says so rather
// than inventing a requirement it does not have.
#[test]
fn requirement_of_a_rule_that_needs_nothing_is_none() {
    // Arrange & Act
    let requirement = OwnedStateRule::new().requirement();

    // Assert
    assert!(requirement.is_none());
}
