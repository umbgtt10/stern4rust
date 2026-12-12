// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

// What a tool refuses: the settings it was given and does not read.

use stern4rust::settings::foreign_settings::ForeignSettings;
use stern4rust::settings::setting::Setting;

fn grout() -> ForeignSettings {
    ForeignSettings::new("grout4rust", vec![Setting::DataTraits])
}

#[test]
fn refuse_of_another_tools_settings_names_each_and_whose_it_is() {
    // Arrange
    let given = [Setting::DataTraits, Setting::HeaderFile];

    // Act
    let failure = grout()
        .refuse("/repo/grout4rust.toml", &given)
        .expect_err("a foreign setting");

    // Assert
    assert_eq!(
        failure.to_string(),
        "/repo/grout4rust.toml sets what grout4rust does not read: `header-file` is \
         stern4rust's; move each to its own tool's configuration"
    );
}

#[test]
fn refuse_of_its_own_settings_passes() {
    // Arrange
    let given = [Setting::DataTraits];

    // Act
    let result = grout().refuse("/repo/grout4rust.toml", &given);

    // Assert
    assert!(result.is_ok());
}

#[test]
fn refuse_of_nothing_passes() {
    // Arrange & Act
    let result = grout().refuse("the command line", &[]);

    // Assert
    assert!(result.is_ok());
}
