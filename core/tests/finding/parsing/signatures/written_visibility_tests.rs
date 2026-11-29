// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

// A restricted visibility as its file writes it, without the spaces a token
// stream puts in; nothing for `pub` and for no visibility at all.

use stern4rust::finding::parsing::signatures::written_visibility::WrittenVisibility;
use syn::parse_str;

fn written(visibility: &str) -> Option<String> {
    WrittenVisibility::restricted(&parse_str(visibility).expect("a visibility"))
}

#[test]
fn restricted_of_each_restricted_form_is_it_as_written() {
    // Arrange
    let forms = [
        "pub(crate)",
        "pub(super)",
        "pub(self)",
        "pub(in crate::store)",
    ];

    // Act
    let found = forms.map(written);

    // Assert
    assert_eq!(found, forms.map(|form| Some(form.to_string())));
}

#[test]
fn restricted_of_pub_and_of_none_is_nothing() {
    // Arrange & Act
    let found = ["pub", ""].map(written);

    // Assert
    assert_eq!(found, [None, None]);
}
