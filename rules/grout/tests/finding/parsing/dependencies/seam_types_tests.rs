// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

// Whether a type is a seam: a trait object, an `impl Trait`, or a type parameter
// bounded by a trait outside the value traits -- as it is, or wrapped in a Box,
// an Rc, an Arc, an Option, a Vec or a reference. A concrete type is not one.
// A seam's traits are the ones it is bounded by, every one of them.

use grout4rust_rules::finding::parsing::dependencies::seam_types::SeamTypes;
use grout4rust_rules::finding::parsing::dependencies::value_markers::ValueMarkers;
use quote::ToTokens;
use stern4rust::source_file::SourceFile;
use syn::ItemStruct;
use syn::Type;
use syn::parse_str;

fn innermost(ty: &str) -> String {
    let checked: Type = parse_str(ty).expect("parses");
    SeamTypes::innermost(&checked).to_token_stream().to_string()
}

fn seam(declaration: &str, ty: &str) -> bool {
    let declared: ItemStruct = parse_str(declaration).expect("parses");
    let checked: Type = parse_str(ty).expect("parses");
    SeamTypes::of(&[&declared.generics], &ValueMarkers::default()).is_seam(&checked)
}

fn traits(declaration: &str, ty: &str) -> Option<Vec<String>> {
    let declared: ItemStruct = parse_str(declaration).expect("parses");
    let checked: Type = parse_str(ty).expect("parses");
    SeamTypes::of(&[&declared.generics], &ValueMarkers::default()).traits(&checked)
}

#[test]
fn innermost_of_a_concrete_path_is_the_path_itself() {
    // Arrange & Act
    let found = (innermost("Store"), innermost("HashMap<u8, Box<dyn Port>>"));

    // Assert
    assert_eq!(
        found,
        (
            String::from("Store"),
            String::from("HashMap < u8 , Box < dyn Port > >")
        )
    );
}

#[test]
fn innermost_of_a_reference_to_wrapped_trait_objects_is_the_trait_object() {
    // Arrange & Act
    let found = innermost("&Vec<Option<std::sync::Arc<(dyn Reporter)>>>");

    // Assert
    assert_eq!(found, "dyn Reporter");
}

#[test]
fn is_seam_of_a_boxed_trait_object_is_true() {
    // Arrange & Act
    let found = seam("struct App {}", "Box<dyn Reporter>");

    // Assert
    assert!(found);
}

#[test]
fn is_seam_of_a_concrete_type_is_false() {
    // Arrange & Act
    let found = (
        seam("struct App {}", "Box<Store>"),
        seam("struct App {}", "String"),
    );

    // Assert
    assert_eq!(found, (false, false));
}

#[test]
fn is_seam_of_a_parenthesised_trait_object_is_true() {
    // Arrange & Act
    let found = seam("struct App {}", "&(dyn Reporter)");

    // Assert
    assert!(found);
}

#[test]
fn is_seam_of_a_reference_to_a_trait_object_is_true() {
    // Arrange & Act
    let found = seam("struct App<'a> {}", "&'a dyn Port");

    // Assert
    assert!(found);
}

#[test]
fn is_seam_of_a_shared_optional_trait_object_is_true() {
    // Arrange & Act
    let found = seam("struct App {}", "Option<Arc<dyn Port + Send>>");

    // Assert
    assert!(found);
}

#[test]
fn is_seam_of_a_type_parameter_bounded_by_a_trait_is_true() {
    // Arrange & Act
    let found = seam("struct App<P: Port> {}", "P");

    // Assert
    assert!(found);
}

// A marker trait over value traits says how its values are copied and
// compared, as the value traits do: a parameter it bounds is data.
#[test]
fn is_seam_of_a_type_parameter_bounded_by_a_value_marker_is_false() {
    // Arrange
    let declared: ItemStruct = parse_str("struct Offer<P: PeerId> { from: P }").expect("parses");
    let markers = ValueMarkers::of(&[SourceFile::new(
        "src/peer_id.rs",
        "pub trait PeerId: Copy + Eq {}\n",
    )]);

    // Act
    let found =
        SeamTypes::of(&[&declared.generics], &markers).is_seam(&parse_str("P").expect("parses"));

    // Assert
    assert!(!found);
}

#[test]
fn is_seam_of_a_type_parameter_bounded_in_a_where_clause_is_true() {
    // Arrange & Act
    let found = seam("struct App<P> where P: Port + Send {}", "Rc<P>");

    // Assert
    assert!(found);
}

#[test]
fn is_seam_of_a_type_parameter_bounded_in_a_where_clause_only_by_value_traits_is_false() {
    // Arrange & Act
    let found = seam("struct App<T> where T: Clone + Debug { item: T }", "T");

    // Assert
    assert!(!found);
}

#[test]
fn is_seam_of_a_type_parameter_bounded_only_by_value_traits_is_false() {
    // Arrange & Act
    let found = seam("struct Wrapper<T: Clone + Debug> {}", "T");

    // Assert
    assert!(!found);
}

#[test]
fn is_seam_of_a_vector_of_boxed_trait_objects_is_true() {
    // Arrange & Act
    let found = seam("struct Registry {}", "Vec<Box<dyn Rule>>");

    // Assert
    assert!(found);
}

// `<Engine>::P` is Engine's own `P`, not the parameter written the same way.
#[test]
fn is_seam_of_an_associated_type_sharing_a_bounded_parameters_name_is_false() {
    // Arrange & Act
    let found = seam("struct App<P: Reporter> { reporter: P }", "<Engine>::P");

    // Assert
    assert!(!found);
}

#[test]
fn is_seam_of_an_impl_trait_is_true() {
    // Arrange & Act
    let found = seam("struct App {}", "impl Port");

    // Assert
    assert!(found);
}

#[test]
fn traits_of_a_concrete_type_is_none() {
    // Arrange & Act
    let found = (
        traits("struct App {}", "Store"),
        traits("struct App {}", "&Box<Store>"),
    );

    // Assert
    assert_eq!(found, (None, None));
}

#[test]
fn traits_of_a_trait_object_names_each_bound() {
    // Arrange & Act
    let found = traits("struct App {}", "&Box<dyn Reporter + Send + 'static>");

    // Assert
    assert_eq!(
        found,
        Some(vec![String::from("Reporter"), String::from("Send")])
    );
}

#[test]
fn traits_of_a_type_parameter_bounded_inline_and_in_a_where_clause_names_both() {
    // Arrange & Act
    let found = traits("struct App<T: Store> where T: Debug { store: T }", "&T");

    // Assert
    assert_eq!(
        found,
        Some(vec![String::from("Store"), String::from("Debug")])
    );
}
