// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

// Every item of a file written `pub(crate)`, `pub(super)`, `pub(self)` or
// `pub(in ...)`, inline modules included, but what another rule judges: a
// method, a constant at the file's top level and a struct's field.

use shuck4rust_rules::finding::model::restricted_item::RestrictedItem;
use shuck4rust_rules::finding::parsing::restricted_item_finder::RestrictedItemFinder;
use syn::parse_file;

fn find(source: &str) -> Vec<RestrictedItem> {
    RestrictedItemFinder::find(&parse_file(source).expect("parses").items)
}

fn kinds_and_names(source: &str) -> Vec<(&'static str, String)> {
    find(source)
        .into_iter()
        .map(|item| (item.kind, item.name))
        .collect()
}

#[test]
fn find_a_union_field_names_its_union() {
    // Arrange & Act
    let found = find("pub union Either {\n    pub(crate) word: u64,\n    pub byte: u8,\n}\n");

    // Assert
    assert_eq!(
        found,
        [RestrictedItem {
            kind: "a union field",
            name: String::from("word"),
            line: 2,
            visibility: String::from("pub(crate)"),
            owner: Some(String::from("union Either")),
        }]
    );
}

#[test]
fn find_an_associated_item_names_its_impl_and_a_trait_impl_s_is_left_alone() {
    // Arrange & Act
    let found = find(
        "impl Store {\n    pub(crate) const LIMIT: u64 = 1;\n    pub(super) type Key = u64;\n    const OWN: u64 = 1;\n}\n\nimpl Bounded for Store {\n    pub(crate) const LIMIT: u64 = 1;\n}\n",
    );

    // Assert
    let owner = Some(String::from("impl Store"));
    assert_eq!(
        found,
        [
            RestrictedItem {
                kind: "an associated constant",
                name: String::from("LIMIT"),
                line: 2,
                visibility: String::from("pub(crate)"),
                owner: owner.clone(),
            },
            RestrictedItem {
                kind: "an associated type",
                name: String::from("Key"),
                line: 3,
                visibility: String::from("pub(super)"),
                owner,
            },
        ]
    );
}

#[test]
fn find_an_item_behind_an_attribute_returns_the_line_naming_it() {
    // Arrange & Act
    let found = find(
        "#[derive(Debug)]\npub(crate) struct Words;\n\n#[allow(unused_imports)]\npub(crate) use crate::words::Words;\n",
    );

    // Assert
    let lines: Vec<usize> = found.iter().map(|item| item.line).collect();
    assert_eq!(lines, [2, 5]);
}

#[test]
fn find_an_item_in_an_inline_module_returns_it_and_its_constants() {
    // Arrange & Act
    let found = kinds_and_names(
        "mod detail {\n    pub(super) const LIMIT: u64 = 1;\n    pub(super) struct Words;\n}\n",
    );

    // Assert
    assert_eq!(
        found,
        [
            ("a constant", String::from("LIMIT")),
            ("a struct", String::from("Words")),
        ]
    );
}

#[test]
fn find_an_item_of_a_foreign_block_returns_it() {
    // Arrange & Act
    let found = kinds_and_names(
        "unsafe extern \"C\" {\n    pub(crate) fn call();\n    pub(crate) static COUNT: u64;\n    pub(crate) type Handle;\n    pub fn open();\n}\n",
    );

    // Assert
    assert_eq!(
        found,
        [
            ("a foreign function", String::from("call")),
            ("a foreign static", String::from("COUNT")),
            ("a foreign type", String::from("Handle")),
        ]
    );
}

#[test]
fn find_each_kind_of_item_returns_its_kind_and_name() {
    // Arrange & Act
    let found = kinds_and_names(
        "pub(crate) extern crate alloc;\npub(crate) use alloc::{vec::Vec as Listed, string::*};\npub(crate) enum Choice {\n    A,\n}\npub(crate) fn free() {}\npub(crate) mod detail;\npub(crate) static COUNT: u64 = 1;\npub(crate) struct Words;\npub(crate) trait Hiding {}\npub(crate) trait Both = Send + Sync;\npub(crate) type Alias = u64;\npub(crate) union Either {\n    word: u64,\n}\n",
    );

    // Assert
    let expected = [
        ("an extern crate", "alloc"),
        ("an import", "alloc::{ vec::Vec as Listed, string::* }"),
        ("an enum", "Choice"),
        ("a function", "free"),
        ("a module", "detail"),
        ("a static", "COUNT"),
        ("a struct", "Words"),
        ("a trait", "Hiding"),
        ("a trait alias", "Both"),
        ("a type alias", "Alias"),
        ("a union", "Either"),
    ]
    .map(|(kind, name)| (kind, String::from(name)));
    assert_eq!(found, expected);
}

#[test]
fn find_pub_and_private_items_returns_nothing() {
    // Arrange & Act
    let found = find(
        "use core::fmt;\npub struct Words;\nstruct Own;\npub trait Hiding {}\npub(crate) struct Kept;\n",
    );

    // Assert
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].name, "Kept");
}

#[test]
fn find_what_another_rule_judges_returns_nothing_beside_the_rest() {
    // Arrange & Act
    let found = kinds_and_names(
        "pub(crate) const LIMIT: u64 = 1;\npub struct Words {\n    pub(crate) held: u64,\n}\nimpl Words {\n    pub(crate) fn held(&self) -> u64 {\n        self.held\n    }\n}\npub(crate) enum Choice {\n    A,\n}\n",
    );

    // Assert
    assert_eq!(found, [("an enum", String::from("Choice"))]);
}
