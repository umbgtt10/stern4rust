// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

// Whether a parameter is a dependency: a seam whose traits are not all value
// traits, value markers, closures, futures, conversions, iterations or byte
// streams. A closure is an algorithm handed in, an iterator or a stream is the
// data on its way, a conversion is a value in another form; none is a part the
// type works with.

use grout4rust_rules::finding::parsing::dependencies::parameter_seams::ParameterSeams;
use grout4rust_rules::finding::parsing::dependencies::value_markers::ValueMarkers;
use stern4rust::source_file::SourceFile;
use syn::ItemStruct;
use syn::Type;
use syn::parse_str;

fn dependency(declaration: &str, ty: &str) -> Option<String> {
    dependency_with(&ValueMarkers::default(), declaration, ty)
}

fn dependency_with(markers: &ValueMarkers, declaration: &str, ty: &str) -> Option<String> {
    let declared: ItemStruct = parse_str(declaration).expect("parses");
    let checked: Type = parse_str(ty).expect("parses");
    ParameterSeams::new(&[&declared.generics], markers).dependency(&checked)
}

#[test]
fn dependency_of_a_byte_stream_is_none() {
    // Arrange & Act
    let found = (
        dependency("struct App {}", "impl Read"),
        dependency("struct App {}", "&mut dyn Write"),
        dependency("struct App {}", "impl BufRead + Send"),
        dependency("struct App {}", "impl AsyncRead + Unpin"),
        dependency("struct App {}", "&mut (dyn AsyncWrite + Unpin)"),
    );

    // Assert
    assert_eq!(found, (None, None, None, None, None));
}

#[test]
fn dependency_of_a_closure_is_none() {
    // Arrange & Act
    let found = (
        dependency("struct App {}", "impl Fn(u8) -> bool"),
        dependency("struct App {}", "&dyn FnMut()"),
        dependency("struct App {}", "Box<dyn FnOnce(u8)>"),
        dependency("struct App<F: Fn(u8)> { f: F }", "F"),
    );

    // Assert
    assert_eq!(found, (None, None, None, None));
}

#[test]
fn dependency_of_a_concrete_type_is_none() {
    // Arrange & Act
    let found = (
        dependency("struct App {}", "Store"),
        dependency("struct App {}", "&Box<Store>"),
    );

    // Assert
    assert_eq!(found, (None, None));
}

#[test]
fn dependency_of_a_container_or_a_configured_data_trait_is_none() {
    // Arrange
    let markers = ValueMarkers::of(&[SourceFile::new(
        "src/collection.rs",
        "pub trait Collection {\n    type Item;\n    fn len(&self) -> usize;\n}\n",
    )])
    .with_data(&[String::from("Numeric")]);

    // Act
    let found = (
        dependency_with(&markers, "struct App {}", "&dyn Collection<Item = u8>"),
        dependency_with(&markers, "struct App {}", "impl Numeric"),
    );

    // Assert
    assert_eq!(found, (None, None));
}

#[test]
fn dependency_of_a_future_is_none() {
    // Arrange & Act
    let found = dependency("struct App {}", "impl Future<Output = ()>");

    // Assert
    assert_eq!(found, None);
}

#[test]
fn dependency_of_a_serialisation_stream_is_none() {
    // Arrange & Act
    let found = (
        dependency("struct App {}", "impl Serializer"),
        dependency("struct App<D: Deserializer<'static>> { d: D }", "D"),
    );

    // Assert
    assert_eq!(found, (None, None));
}

#[test]
fn dependency_of_a_trait_object_names_its_trait() {
    // Arrange & Act
    let found = dependency("struct App {}", "&dyn SourceTree");

    // Assert
    assert_eq!(found.as_deref(), Some("SourceTree"));
}

#[test]
fn dependency_of_a_trait_object_with_value_bounds_names_only_its_behaviour() {
    // Arrange & Act
    let found = dependency("struct App {}", "Arc<dyn Observer + Send + Sync>");

    // Assert
    assert_eq!(found.as_deref(), Some("Observer"));
}

#[test]
fn dependency_of_a_type_parameter_bounded_by_a_value_marker_is_none() {
    // Arrange
    let markers = ValueMarkers::of(&[SourceFile::new(
        "src/peer_id.rs",
        "pub trait PeerId: Copy + Eq {}\n",
    )]);

    // Act
    let found = dependency_with(&markers, "struct App<P: PeerId> { peer: P }", "P");

    // Assert
    assert_eq!(found, None);
}

#[test]
fn dependency_of_a_type_parameter_bounded_by_behaviour_names_the_behaviour() {
    // Arrange & Act
    let found = (
        dependency("struct App<S: Store + Clone> { store: S }", "&S"),
        dependency("struct App<T: ?Sized + Store> { store: Box<T> }", "&T"),
    );

    // Assert
    assert_eq!(
        found,
        (Some(String::from("Store")), Some(String::from("Store")))
    );
}

#[test]
fn dependency_of_a_value_trait_object_is_none() {
    // Arrange & Act
    let found = (
        dependency("struct App {}", "&dyn Debug"),
        dependency("struct App {}", "&(dyn Error + Send)"),
    );

    // Assert
    assert_eq!(found, (None, None));
}

#[test]
fn dependency_of_an_iteration_or_a_conversion_is_none() {
    // Arrange & Act
    let found = (
        dependency("struct App {}", "impl IntoIterator<Item = u8>"),
        dependency("struct App {}", "impl Iterator<Item = u8>"),
        dependency("struct App {}", "impl Into<String>"),
        dependency("struct App {}", "impl ToString"),
        dependency("struct App {}", "impl Borrow<str>"),
    );

    // Assert
    assert_eq!(found, (None, None, None, None, None));
}

#[test]
fn dependency_of_several_behaviours_names_them_all() {
    // Arrange & Act
    let found = dependency("struct App {}", "&(dyn Store + Ledger)");

    // Assert
    assert_eq!(found.as_deref(), Some("Store + Ledger"));
}
