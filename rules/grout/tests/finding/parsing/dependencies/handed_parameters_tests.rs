// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

// The parameters a body hands into what it builds: a field of a struct literal,
// an argument to a type's own function or a variant -- `Node::spawn(t)`,
// `Watched(o)` --, a builder's `with_*` step, or a moving closure's capture; each
// as it is or passed in another way `PassedIn` reads. A parameter a body calls
// on, or hands to a free function or a method of its own, is used, not handed.

use grout4rust_rules::finding::parsing::dependencies::handed_parameters::HandedParameters;
use syn::ItemFn;
use syn::parse_str;

fn handed(function: &str, parameter: &str) -> bool {
    let parsed: ItemFn = parse_str(function).expect("parses");
    HandedParameters::of(&parsed.sig, &parsed.block, "Recipe").contains(parameter)
}

#[test]
fn contains_of_a_parameter_bound_to_a_local_first_is_true() {
    // Arrange & Act
    let found = handed(
        "fn node(observer: Arc<dyn Observer>) -> Node { let shared = observer.clone(); Node::new(shared) }",
        "observer",
    );

    // Assert
    assert!(found);
}

#[test]
fn contains_of_a_parameter_captured_by_a_borrowing_closure_is_false() {
    // Arrange & Act
    let found = handed(
        "fn counts(tree: &dyn SourceTree) -> Vec<usize> { paths().iter().map(|path| tree.count(path)).collect() }",
        "tree",
    );

    // Assert
    assert!(!found);
}

#[test]
fn contains_of_a_parameter_captured_by_a_moving_closure_is_true() {
    // Arrange & Act
    let found = handed(
        "fn factory(observer: Arc<dyn Observer>) -> Factory { Box::new(move |height| observer.seen(height)) }",
        "observer",
    );

    // Assert
    assert!(found);
}

#[test]
fn contains_of_a_parameter_handed_to_a_builder_step_is_true() {
    // Arrange & Act
    let found = handed(
        "fn node(observer: Arc<dyn Observer>) -> Node { NodeBuilder::new().with_observer(observer).build() }",
        "observer",
    );

    // Assert
    assert!(found);
}

#[test]
fn contains_of_a_parameter_handed_to_a_free_function_or_a_method_is_false() {
    // Arrange & Act
    let found = (
        handed(
            "fn scanned(tree: &dyn SourceTree) -> Vec<File> { parse_files(tree, &paths()) }",
            "tree",
        ),
        handed(
            "fn scanned(tree: &dyn SourceTree) -> Vec<File> { scanner().scan(tree) }",
            "tree",
        ),
    );

    // Assert
    assert_eq!(found, (false, false));
}

#[test]
fn contains_of_a_parameter_handed_to_a_type_s_function_or_a_variant_is_true() {
    // Arrange & Act
    let found = (
        handed(
            "fn node(peer: u64, transport: Box<dyn Transport>) -> Node { Node::spawn(peer, transport) }",
            "transport",
        ),
        handed(
            "fn books(observer: Arc<dyn Observer>) -> Padrino { Padrino::new(Box::new(observer)) }",
            "observer",
        ),
        handed(
            "fn watched(observer: Arc<dyn Observer>) -> Watched { Watched(observer.clone()) }",
            "observer",
        ),
    );

    // Assert
    assert_eq!(found, (true, true, true));
}

#[test]
fn contains_of_a_parameter_in_a_struct_literal_is_true() {
    // Arrange & Act
    let found = handed(
        "fn node(transport: Box<dyn Transport>) -> Node { Node { transport, size: 0 } }",
        "transport",
    );

    // Assert
    assert!(found);
}

#[test]
fn contains_of_a_parameter_used_as_a_receiver_is_false() {
    // Arrange & Act
    let found = (
        handed(
            "fn counted(tree: &dyn SourceTree) -> usize { tree.count() }",
            "tree",
        ),
        handed(
            "fn report(tree: &dyn SourceTree) -> Report { Report::of(tree.files()) }",
            "tree",
        ),
    );

    // Assert
    assert_eq!(found, (false, false));
}

#[test]
fn names_lists_every_parameter_handed_and_no_other() {
    // Arrange
    let parsed: ItemFn = parse_str(
        "fn node(transport: Box<dyn Transport>, clock: &dyn Clock, observer: Arc<dyn Observer>) -> Node { Node { transport, born: clock.now(), watch: Box::new(move || observer.seen()) } }",
    )
    .expect("parses");

    let handed = HandedParameters::of(&parsed.sig, &parsed.block, "Recipe");

    // Act
    let names = handed.names();

    // Assert
    assert_eq!(names, vec!["observer", "transport"]);
}

#[test]
fn targets_of_a_handed_parameter_names_the_types_it_went_into() {
    // Arrange
    let parsed: ItemFn = parse_str(
        "fn scheme(observer: Arc<dyn Observer>, transport: Box<dyn Transport>, clock: Arc<dyn Clock>) -> Scheme { let node = Node { transport }; Scheme { padrino: Padrino::new(observer), run: Box::new(move || clock.now()) } }",
    )
    .expect("parses");

    // Act
    let handed = HandedParameters::of(&parsed.sig, &parsed.block, "Recipe");

    // Assert
    assert_eq!(
        (
            handed.targets("observer").cloned().map(Vec::from_iter),
            handed.targets("transport").cloned().map(Vec::from_iter),
            handed.targets("clock").cloned().map(Vec::from_iter),
            handed.targets("node").cloned().map(Vec::from_iter),
        ),
        (
            Some(vec![String::from("Padrino")]),
            Some(vec![String::from("Node")]),
            Some(Vec::new()),
            None,
        )
    );
}
