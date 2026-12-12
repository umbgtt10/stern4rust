// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

// The settings only one tool reads, with the key each is written under and the
// tool that reads it.

use stern4rust::settings::setting::Setting;

const EVERY: [Setting; 4] = [
    Setting::DataTraits,
    Setting::HeaderFile,
    Setting::MaxFilesPerDirectory,
    Setting::MaxSubfoldersPerDirectory,
];

// Only the header file stands between a tool and a rule it would otherwise
// leave out.
#[test]
fn enabling_is_stated_for_the_header_file_alone() {
    // Arrange & Act
    let enabling: Vec<Option<&str>> = EVERY.iter().map(|setting| setting.enabling()).collect();

    // Assert
    assert_eq!(
        enabling,
        [
            None,
            Some("pass --header-file to enable the header rule"),
            None,
            None
        ]
    );
}

#[test]
fn key_is_the_one_a_config_file_writes() {
    // Arrange & Act
    let keys: Vec<&str> = EVERY.iter().map(|setting| setting.key()).collect();

    // Assert
    assert_eq!(
        keys,
        [
            "data-traits",
            "header-file",
            "max-files-per-directory",
            "max-subfolders-per-directory"
        ]
    );
}

#[test]
fn owner_is_the_tool_that_reads_it() {
    // Arrange & Act
    let owners: Vec<&str> = EVERY.iter().map(|setting| setting.owner()).collect();

    // Assert
    assert_eq!(
        owners,
        ["grout4rust", "stern4rust", "stern4rust", "stern4rust"]
    );
}
