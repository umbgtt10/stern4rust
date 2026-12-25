// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

// The walked files arranged as the directories they sit in.
//
// A registry declares the files beside it and the folders directly beneath it,
// so "is this file reached" is only answerable of a directory as a whole.
//
// Two decisions carry weight. `main.rs` counts as a registry alongside `lib.rs`,
// because a file declared only from `main.rs` is reached and reporting it would
// send the reader to add a line that already exists elsewhere. And a subfolder
// is a module only when it has a registry of its own -- one without is
// `tests-layout`'s finding, and declaring it would not compile.

use stern4rust::source::source_file::SourceFile;
use stern4rust::source::source_path::SourcePath;
use stern4rust_rules::finding::model::package_tree::PackageTree;

fn path(text: &str) -> SourcePath {
    SourcePath::new(text.to_string())
}

fn tree(paths: &[&str]) -> PackageTree {
    let files: Vec<SourceFile> = paths
        .iter()
        .map(|path| SourceFile::new(path, "\n"))
        .collect();
    PackageTree::of(&files)
}

// Ancestors are included even when they hold no file of their own, and the
// package root is one of them. A `src/` whose sources all live one level down is
// still a directory, and a rule counting what it contains has to be able to ask
// about it -- without this, a tree of nothing but subfolders is invisible.
#[test]
fn directories_includes_every_ancestor_not_only_those_holding_files() {
    // Arrange
    let tree = tree(&["src/rules/mod.rs", "tests/all_tests.rs"]);

    // Act
    let directories = tree.directories();

    // Assert
    assert_eq!(
        directories,
        [&path(""), &path("src"), &path("src/rules"), &path("tests")]
    );
}

#[test]
fn expected_modules_in_counts_a_sibling_file() {
    // Arrange
    let tree = tree(&["src/lib.rs", "src/widget.rs"]);

    // Act
    let expected = tree.expected_modules_in(&path("src"));

    // Assert
    assert_eq!(expected, ["widget"]);
}

// A subfolder with a registry is a module in its own right.
#[test]
fn expected_modules_in_counts_a_subfolder_that_has_a_registry() {
    // Arrange
    let tree = tree(&["src/lib.rs", "src/rules/mod.rs", "src/rules/alpha.rs"]);

    // Act
    let expected = tree.expected_modules_in(&path("src"));

    // Assert
    assert_eq!(expected, ["rules"]);
}

// Without a registry the folder cannot be declared yet, so demanding it would
// instruct the reader to write a line that would not compile.
#[test]
fn expected_modules_in_ignores_a_subfolder_without_a_registry() {
    // Arrange
    let tree = tree(&["src/lib.rs", "src/loose/alpha.rs"]);

    // Act
    let expected = tree.expected_modules_in(&path("src"));

    // Assert
    assert!(expected.is_empty(), "expected none, got {expected:?}");
}

// A registry does not declare itself.
#[test]
fn expected_modules_in_ignores_the_registries_themselves() {
    // Arrange
    let tree = tree(&["src/lib.rs", "src/main.rs"]);

    // Act
    let expected = tree.expected_modules_in(&path("src"));

    // Assert
    assert!(expected.is_empty(), "expected none, got {expected:?}");
}

#[test]
fn files_in_lists_the_files_of_one_directory() {
    // Arrange
    let tree = tree(&["src/lib.rs", "src/widget.rs", "tests/all_tests.rs"]);

    // Act
    let files = tree.files_in(&path("src"));

    // Assert
    assert_eq!(files, [&path("src/lib.rs"), &path("src/widget.rs")]);
}

#[test]
fn registries_in_of_a_directory_without_one_is_empty() {
    // Arrange
    let tree = tree(&["src/widget.rs"]);

    // Act
    let registries = tree.registries_in(&path("src"));

    // Assert
    assert!(registries.is_empty(), "expected none, got {registries:?}");
}

// lib.rs is the index and main.rs is an entry point, so an offence about a
// missing declaration belongs on lib.rs when a package has both.
#[test]
fn registries_in_puts_lib_ahead_of_main() {
    // Arrange
    let tree = tree(&["src/main.rs", "src/lib.rs"]);

    // Act
    let registries = tree.registries_in(&path("src"));

    // Assert
    assert_eq!(registries, [&path("src/lib.rs"), &path("src/main.rs")]);
}

#[test]
fn subdirectories_of_lists_only_the_directories_directly_beneath() {
    // Arrange
    let tree = tree(&["src/lib.rs", "src/rules/mod.rs", "src/rules/deep/mod.rs"]);

    // Act
    let found = tree.subdirectories_of(&path("src"));

    // Assert
    assert_eq!(found, [&path("src/rules")]);
}
