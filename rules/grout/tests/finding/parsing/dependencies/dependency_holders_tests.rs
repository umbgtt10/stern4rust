// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

// The types that hold a dependency, read from every file of the workspace: each
// struct with a field a parameter of its type would be a dependency as, and,
// for the records among them -- no behaviour, no build -- the first such field.
// A record holding one carries the dependency wherever it is handed.

use grout4rust_rules::finding::parsing::dependencies::dependency_holders::DependencyHolders;
use grout4rust_rules::finding::parsing::dependencies::value_markers::ValueMarkers;
use stern4rust::source_file::SourceFile;

fn holders(files: &[(&str, &str)]) -> DependencyHolders {
    let sources: Vec<SourceFile> = files
        .iter()
        .map(|(path, contents)| SourceFile::new(path, contents))
        .collect();
    DependencyHolders::of(&sources, &ValueMarkers::of(&sources))
}

#[test]
fn declares_of_a_struct_or_an_enum_is_true_and_of_an_alias_false() {
    // Arrange
    let found = holders(&[(
        "src/config.rs",
        "pub struct Config {\n    pub size: usize,\n}\n\npub enum Failure {\n    Missing,\n}\n\npub type BoxedScheme = Box<dyn Scheme>;\n",
    )]);

    // Act
    let declared = (
        found.declares("Config"),
        found.declares("Failure"),
        found.declares("BoxedScheme"),
        found.declares("Elsewhere"),
    );

    // Assert
    assert_eq!(declared, (true, true, false, false));
}

#[test]
fn holds_of_a_builder_holding_a_dependency_is_true() {
    // Arrange
    let found = holders(&[(
        "src/app_builder.rs",
        "pub struct AppBuilder {\n    reporter: Option<Box<dyn Reporter>>,\n}\n\nimpl AppBuilder {\n    pub fn build(self) -> App {\n        App::new(self.reporter.unwrap())\n    }\n}\n",
    )]);

    // Act
    let held = (found.holds("AppBuilder"), found.record_field("AppBuilder"));

    // Assert
    assert_eq!(held, (true, None));
}

// A type holding one that holds a dependency holds it too, as a value of it
// carries the part; a record is judged by its own fields alone.
#[test]
fn holds_of_a_type_holding_a_holder_is_true() {
    // Arrange
    let found = holders(&[
        (
            "src/protocol.rs",
            "pub struct Protocol {\n    transport: Box<dyn Transport>,\n}\n\nimpl Protocol {\n    pub fn step(&self) {}\n}\n",
        ),
        (
            "src/node.rs",
            "pub struct Shared {\n    pub protocol: Rc<RefCell<Protocol>>,\n}\n\npub enum Node {\n    Task(Shared),\n    Process { pid: u32 },\n}\n",
        ),
    ]);

    // Act
    let held = (
        found.holds("Shared"),
        found.holds("Node"),
        found.record_field("Shared"),
    );

    // Assert
    assert_eq!(held, (true, true, None));
}

#[test]
fn holds_of_a_type_no_file_declares_is_false() {
    // Arrange
    let found = holders(&[("src/app.rs", "pub struct App {\n    size: usize,\n}\n")]);

    // Act
    let held = (found.holds("App"), found.holds("Elsewhere"));

    // Assert
    assert_eq!(held, (false, false));
}

// Whether a value of one type holds a value of another, through its fields and
// the fields of the workspace's types they name, however deep.
#[test]
fn holds_type_of_a_type_holding_another_through_its_fields_is_true() {
    // Arrange
    let found = holders(&[(
        "src/scheme.rs",
        "pub struct Scheme {\n    padrino: Rc<Padrino>,\n}\n\npub struct Outer {\n    scheme: Scheme,\n}\n",
    )]);

    // Act
    let held = (
        found.holds_type("Scheme", "Padrino"),
        found.holds_type("Outer", "Padrino"),
        found.holds_type("Scheme", "Other"),
        found.holds_type("Elsewhere", "Padrino"),
    );

    // Assert
    assert_eq!(held, (true, true, false, false));
}

#[test]
fn record_field_of_a_record_holding_a_bounded_parameter_names_it() {
    // Arrange
    let found = holders(&[(
        "src/facts.rs",
        "pub struct Facts<S: Store> {\n    pub store: S,\n}\n",
    )]);

    // Act
    let held = found.record_field("Facts");

    // Assert
    assert_eq!(held, Some("store"));
}

#[test]
fn record_field_of_a_record_holding_a_dependency_names_the_first_dependency() {
    // Arrange
    let found = holders(&[(
        "src/context.rs",
        "pub struct Context<'a> {\n    pub height: u64,\n    pub verifier: &'a dyn Verifier,\n    pub signers: Arc<dyn Signers>,\n}\n",
    )]);

    // Act
    let held = (found.holds("Context"), found.record_field("Context"));

    // Assert
    assert_eq!(held, (true, Some("verifier")));
}

#[test]
fn record_field_of_a_record_holding_only_data_and_closures_is_none() {
    // Arrange
    let found = holders(&[(
        "src/filter.rs",
        "pub struct Filter {\n    pub keep: Box<dyn Fn(u8) -> bool>,\n    pub size: usize,\n    pub label: Box<dyn Debug>,\n}\n",
    )]);

    // Act
    let held = (found.holds("Filter"), found.record_field("Filter"));

    // Assert
    assert_eq!(held, (false, None));
}

#[test]
fn record_field_of_a_record_in_a_test_module_is_none() {
    // Arrange
    let found = holders(&[(
        "src/context.rs",
        "#[cfg(test)]\nmod tests {\n    pub struct Context<'a> {\n        pub verifier: &'a dyn Verifier,\n    }\n}\n",
    )]);

    // Act
    let held = (found.holds("Context"), found.record_field("Context"));

    // Assert
    assert_eq!(held, (false, None));
}

#[test]
fn record_field_of_an_object_holding_a_dependency_is_none() {
    // Arrange
    let found = holders(&[(
        "src/scanner.rs",
        "pub struct Scanner {\n    tree: Box<dyn SourceTree>,\n}\n\nimpl Scanner {\n    pub fn scan(&self) -> usize {\n        self.tree.count()\n    }\n}\n",
    )]);

    // Act
    let held = (found.holds("Scanner"), found.record_field("Scanner"));

    // Assert
    assert_eq!(held, (true, None));
}
