// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

// What a function's return type composes: a dependency or a type holding one,
// anywhere in it; and which handed parameters went into what it returns --
// where it could hold any part, or holds the other crate's type a part went
// into.

use grout4rust_rules::finding::parsing::dependencies::dependency_holders::DependencyHolders;
use grout4rust_rules::finding::parsing::dependencies::handed_parameters::HandedParameters;
use grout4rust_rules::finding::parsing::dependencies::parameter_seams::ParameterSeams;
use grout4rust_rules::finding::parsing::dependencies::returned_parts::ReturnedParts;
use grout4rust_rules::finding::parsing::dependencies::value_markers::ValueMarkers;
use stern4rust::source_file::SourceFile;
use syn::Generics;
use syn::ItemFn;
use syn::ReturnType;
use syn::Type;
use syn::parse_str;

const DECLARED: &str = "pub struct Node {\n    transport: Box<dyn Transport>,\n}\n\npub struct Config {\n    pub size: usize,\n}\n\npub enum Failure {\n    Missing,\n}\n\npub struct Scheme {\n    padrino: Padrino,\n}\n";

fn composed(function: &str, owner: &str) -> Vec<String> {
    let parsed: ItemFn = parse_str(function).expect("parses");
    let handed = HandedParameters::of(&parsed.sig, &parsed.block, owner);
    let ReturnType::Type(_, output) = &parsed.sig.output else {
        panic!("returns a value");
    };
    parts(owner).composed(&handed, output).into_iter().collect()
}

fn composes(ty: &str, owner: &str) -> bool {
    let checked: Type = parse_str(ty).expect("parses");
    let seams = ParameterSeams::new(&[&Generics::default()], &ValueMarkers::default());
    parts(owner).composes(&checked, &seams)
}

fn parts(owner: &str) -> ReturnedParts {
    let sources = [SourceFile::new("src/declared.rs", DECLARED)];
    ReturnedParts::new(
        DependencyHolders::of(&sources, &ValueMarkers::of(&sources)),
        owner,
    )
}

#[test]
fn composed_of_a_part_handed_into_another_crate_s_type_names_it_where_the_return_holds_that_type() {
    // Arrange & Act
    let found = (
        composed(
            "fn scheme(observer: Arc<dyn Observer>) -> Scheme { Scheme { padrino: Padrino::new(observer) } }",
            "",
        ),
        composed(
            "fn verdict(verifier: &dyn Verifier) -> Config { Config { size: Certificate::check(verifier) } }",
            "",
        ),
    );

    // Assert
    assert_eq!(found, (vec![String::from("observer")], Vec::new()));
}

#[test]
fn composed_of_a_part_handed_into_what_could_hold_it_names_it_and_into_a_standard_value_not() {
    // Arrange & Act
    let found = (
        composed(
            "fn books(observer: Arc<dyn Observer>) -> Padrino { Padrino::new(observer) }",
            "",
        ),
        composed(
            "fn configure(source: &dyn ConfigSource) -> Result<Config, Failure> { Config::load(source) }",
            "",
        ),
        composed(
            "fn checked(verifier: &dyn Verifier) -> bool { Certificate::verify(verifier) }",
            "",
        ),
    );

    // Assert
    assert_eq!(
        found,
        (vec![String::from("observer")], Vec::new(), Vec::new())
    );
}

#[test]
fn composes_of_a_dependency_or_a_holder_anywhere_in_it_is_true() {
    // Arrange & Act
    let found = (
        composes("Box<dyn Coordinator>", ""),
        composes("Result<Node, Failure>", ""),
        composes("Self", "Node"),
        composes("Self", "Config"),
        composes("usize", ""),
    );

    // Assert
    assert_eq!(found, (true, true, true, false, false));
}

#[test]
fn named_of_a_wrapped_path_is_its_last_segment() {
    // Arrange
    let wrapped: Type = parse_str("&Box<crate::nodes::Node>").expect("parses");
    let object: Type = parse_str("&dyn Transport").expect("parses");

    // Act
    let found = (
        ReturnedParts::named(&wrapped),
        ReturnedParts::named(&object),
    );

    // Assert
    assert_eq!(found, (Some(String::from("Node")), None));
}
