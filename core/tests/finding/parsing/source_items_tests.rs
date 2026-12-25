// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

// The parsed items of a file under a source root, or none, and the offences a
// rule finds in them. The rules that judge `src/` alone each opened with the
// same guard and parse and closed with the same find-then-judge.

use stern4rust::finding::parsing::signatures::authored_signatures::AuthoredSignatures;
use stern4rust::finding::parsing::source_items::SourceItems;
use stern4rust::reporting::offence::Offence;
use stern4rust::source::source_file::SourceFile;
use syn::Item;
use syn::Signature;
use syn::Type;
use syn::parse_file;

const ROOT: &str = "src/";

fn every_item(items: &[Item]) -> Vec<&Item> {
    items.iter().collect()
}

fn named_return(ty: &Type) -> Option<String> {
    match ty {
        Type::Path(path) => path
            .path
            .segments
            .last()
            .map(|segment| segment.ident.to_string()),
        _ => None,
    }
}

fn one_offence(_file: &SourceFile, _item: &Item) -> Vec<Offence> {
    vec![Offence::new(
        "src/lib.rs",
        1,
        "probe",
        String::from("found"),
        String::from("none"),
    )]
}

fn returning(file: &SourceFile, signature: &Signature, found: String) -> Offence {
    Offence::new(
        file.relative_path(),
        1,
        "probe",
        format!("{} returns {found}", signature.ident),
        String::from("none"),
    )
}

// A rule judging return types hands in which signatures, what to look for in a
// return type, and how to say what it found; the rest is the same for each.
#[test]
fn in_returns_reports_each_signature_whose_return_type_holds_what_is_looked_for() {
    // Arrange
    let file = SourceFile::new(
        "src/store.rs",
        "pub fn read() -> Shelf {\n    Shelf\n}\n\npub fn count() -> (u8, u8) {\n    (0, 0)\n}\n\npub fn run() {}\n",
    );

    // Act
    let offences =
        SourceItems::in_returns(ROOT, &file, AuthoredSignatures::of, named_return, returning);

    // Assert
    let descriptions: Vec<&str> = offences
        .iter()
        .map(|offence| offence.description())
        .collect();
    assert_eq!(descriptions, ["read returns Shelf"]);
}

#[test]
fn live_of_items_flattens_inline_modules_and_leaves_test_code_out() {
    // Arrange
    let syntax = parse_file(
        "struct Kept;\n\nmod inner {\n    struct Nested;\n}\n\n#[cfg(test)]\nmod tests {\n    struct Fake;\n}\n\n#[cfg(test)]\nstruct Gated;\n",
    )
    .expect("parses");

    // Act
    let names: Vec<String> = SourceItems::live(&syntax.items)
        .into_iter()
        .filter_map(|item| match item {
            Item::Struct(declared) => Some(declared.ident.to_string()),
            _ => None,
        })
        .collect();

    // Assert
    assert_eq!(names, ["Kept", "Nested"]);
}

// A gate leaves out whatever it sits on: a function, a constant, an enum, an
// impl, as much as a module or a struct.
#[test]
fn live_of_items_leaves_out_every_kind_of_gated_item() {
    // Arrange
    let syntax = parse_file(
        "fn kept() {}\n\n#[cfg(test)]\nfn probe() {}\n\n#[cfg(test)]\nconst LIMIT: u8 = 1;\n\n#[cfg(test)]\nenum Mode {}\n\n#[cfg(test)]\nimpl Kept {}\n",
    )
    .expect("parses");

    // Act
    let live = SourceItems::live(&syntax.items);

    // Assert
    assert_eq!(live.len(), 1);
    assert!(matches!(live[0], Item::Fn(_)));
}

#[test]
fn offences_for_a_file_outside_the_root_returns_nothing() {
    // Arrange
    let file = SourceFile::new("tests/lib_tests.rs", "fn first() {}");

    // Act
    let offences = SourceItems::offences(ROOT, &file, every_item, one_offence);

    // Assert
    assert!(offences.is_empty());
}

#[test]
fn offences_judges_every_item_found_in_a_file_inside_the_root() {
    // Arrange
    let file = SourceFile::new("src/lib.rs", "fn first() {}\nfn second() {}");

    // Act
    let offences = SourceItems::offences(ROOT, &file, every_item, one_offence);

    // Assert
    assert_eq!(offences.len(), 2);
}

#[test]
fn under_with_a_file_inside_the_root_returns_its_items() {
    // Arrange
    let file = SourceFile::new("src/lib.rs", "fn first() {}\nfn second() {}");

    // Act
    let items = SourceItems::under(ROOT, &file);

    // Assert
    assert_eq!(items.len(), 2);
}

#[test]
fn under_with_a_file_outside_the_root_returns_nothing() {
    // Arrange
    let file = SourceFile::new("tests/lib_tests.rs", "fn first() {}");

    // Act
    let items = SourceItems::under(ROOT, &file);

    // Assert
    assert!(items.is_empty());
}

// A file that does not parse is rustc's to report, not a rule's.
#[test]
fn under_with_a_file_that_does_not_parse_returns_nothing() {
    // Arrange
    let file = SourceFile::new("src/lib.rs", "fn (");

    // Act
    let items = SourceItems::under(ROOT, &file);

    // Assert
    assert!(items.is_empty());
}
