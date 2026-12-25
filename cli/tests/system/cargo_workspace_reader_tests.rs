// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

// Turning the requested packages into directories to walk.
//
// The case that matters most is a package name that does not exist. Returning an
// empty result there would let a typo in a gate script scan nothing and report
// success, which is the failure mode that makes a green gate meaningless -- so
// it is an error instead.

use cargo_metadata::MetadataCommand;
use std::env;
use std::fs;
use std::path::Path;
use std::path::PathBuf;
use stern4rust::settings::config::Config;
use stern4rust::settings::manifest_resolver::ManifestResolver;
use stern4rust::settings::workspace_description::WorkspaceDescription;
use stern4rust::settings::workspace_reader::WorkspaceReader;
use stern4rust_cli::system::cargo_workspace_reader::CargoWorkspaceReader;

fn config_for(packages: &[&str]) -> Config {
    Config {
        packages: packages.iter().map(|name| (*name).to_string()).collect(),
        ..Config::default()
    }
}

fn described(manifest: &Path) -> WorkspaceDescription {
    CargoWorkspaceReader::new(Some(manifest.to_path_buf()))
        .describe()
        .expect("cargo describes the workspace")
}

// A package alone in a directory of its own, outside this repository's
// workspace.
fn probe_package(name: &str, dependencies: &str) -> PathBuf {
    let path = env::temp_dir().join(format!("stern4rust_resolver_{name}"));
    let _ = fs::remove_dir_all(&path);
    fs::create_dir_all(path.join("src")).expect("create the package");
    fs::write(
        path.join("Cargo.toml"),
        format!(
            "[package]\nname = \"probe\"\nversion = \"0.1.0\"\nedition = \"2021\"\n\n{dependencies}"
        ),
    )
    .expect("write the manifest");
    fs::write(path.join("src/lib.rs"), "").expect("write the library");
    path
}

// A workspace of one member declaring a plain and a target-specific dependency.
fn probe_workspace(name: &str) -> PathBuf {
    let root = env::temp_dir().join(format!("stern4rust_resolver_{name}"));
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(root.join("member/src")).expect("create the member");
    fs::write(
        root.join("Cargo.toml"),
        "[workspace]\nmembers = [\"member\"]\nresolver = \"2\"\n",
    )
    .expect("write the root manifest");
    fs::write(
        root.join("member/Cargo.toml"),
        "[package]\nname = \"member\"\nversion = \"0.1.0\"\nedition = \"2021\"\n\n[dependencies]\nanyhow = \"1\"\n\n[target.'cfg(unix)'.dependencies]\nnix = \"0.29\"\n",
    )
    .expect("write the member manifest");
    fs::write(root.join("member/src/lib.rs"), "").expect("write the library");
    root
}

fn this_workspace() -> WorkspaceDescription {
    described(Path::new("Cargo.toml"))
}

#[test]
fn declared_dependencies_of_a_member_reads_its_target_tables() {
    // Arrange
    let root = probe_workspace("declared_targets");

    // Act
    let declared = ManifestResolver::declared_dependencies(&described(&root.join("Cargo.toml")));

    // Assert
    let found: Vec<(&str, Option<&str>)> = declared
        .iter()
        .map(|dependency| (dependency.name(), dependency.target()))
        .collect();
    assert_eq!(found, [("anyhow", None), ("nix", Some("cfg(unix)"))]);
}

// A single package is no workspace, and still declares what it declares: a
// rule about the package's own manifest must not stand down outside one.
#[test]
fn declared_dependencies_of_a_package_outside_a_workspace_names_its_entries() {
    // Arrange
    let root = probe_package(
        "outside",
        "[dependencies]\nserde = \"1\"\n\n[dev-dependencies]\nserde = \"1\"\n",
    );

    // Act
    let declared = ManifestResolver::declared_dependencies(&described(&root.join("Cargo.toml")));

    // Assert
    let found: Vec<(&str, &str, &str)> = declared
        .iter()
        .map(|dependency| {
            (
                dependency.manifest(),
                dependency.section(),
                dependency.name(),
            )
        })
        .collect();
    assert_eq!(
        found,
        [
            ("Cargo.toml", "dependencies", "serde"),
            ("Cargo.toml", "dev-dependencies", "serde"),
        ]
    );
}

#[test]
fn declared_dependencies_of_this_workspace_names_each_members_manifest() {
    // Arrange
    let workspace = this_workspace();

    // Act
    let declared = ManifestResolver::declared_dependencies(&workspace);

    // Assert
    assert!(
        declared
            .iter()
            .any(|dependency| dependency.manifest() == "core/Cargo.toml"
                && dependency.name() == "syn"),
        "{declared:?}"
    );
}

#[test]
fn describe_with_a_manifest_that_does_not_exist_fails_in_cargos_own_words() {
    // Arrange
    let reader = CargoWorkspaceReader::new(Some(PathBuf::from("no/such/Cargo.toml")));

    // Act
    let failure = reader.describe().expect_err("no manifest");

    // Assert
    assert!(
        failure.to_string().contains("no/such/Cargo.toml"),
        "{failure}"
    );
}

#[test]
fn packages_names_the_package_it_could_not_find() {
    // Arrange
    let config = config_for(&["no-such-package"]);

    // Act
    let error = ManifestResolver::packages(&this_workspace(), &config).expect_err("an error");

    // Assert
    assert!(error.to_string().contains("no-such-package"));
}

// A typo must fail loudly rather than scan nothing and pass.
#[test]
fn packages_of_an_unknown_package_is_an_error() {
    // Arrange
    let config = config_for(&["no-such-package"]);

    // Act
    let result = ManifestResolver::packages(&this_workspace(), &config);

    // Assert
    assert!(result.is_err());
}

// A name that is not in the workspace is an error rather than an empty result,
// so a typo in a gate script cannot scan nothing and report success.
#[test]
fn packages_of_an_unknown_package_returns_an_error() {
    // Arrange
    let config = config_for(&["no-such-package"]);

    // Act
    let result = ManifestResolver::packages(&this_workspace(), &config);

    // Assert
    assert!(result.is_err());
}

#[test]
fn packages_of_this_crate_by_name_returns_its_directory() {
    // Arrange
    let config = config_for(&["cargo-stern4rust"]);

    // Act
    let roots = ManifestResolver::packages(&this_workspace(), &config).expect("resolve");

    // Assert
    assert_eq!(roots.len(), 1);
    assert!(Path::new(roots[0].root().join("Cargo.toml").as_str()).exists());
}

// The expectation `spdx-matches-manifest` holds every header to, taken from the
// package being judged rather than from a flag -- and carried on the package
// rather than aggregated across the run.
#[test]
fn packages_of_this_crate_carries_the_licence_its_manifest_declares() {
    // Arrange
    let config = config_for(&["cargo-stern4rust"]);

    // Act
    let packages =
        ManifestResolver::packages(&this_workspace(), &config).expect("resolve packages");

    // Assert
    assert_eq!(packages.len(), 1);
    assert_eq!(packages[0].name(), "cargo-stern4rust");
    assert_eq!(packages[0].license(), Some("MIT"));
}

// This repository is a workspace of nine members, so a scan naming no package
// resolves to all nine. Asserted by name rather than by count alone: a count of
// nine would still pass if the wrong nine came back.
#[test]
fn packages_without_a_named_package_returns_every_workspace_member() {
    // Arrange
    let config = config_for(&[]);

    // Act
    let roots = ManifestResolver::packages(&this_workspace(), &config).expect("resolve");

    // Assert
    let names: Vec<String> = roots
        .iter()
        .map(|package| package.name().to_string())
        .collect();
    assert_eq!(names.len(), 9);
    assert!(names.contains(&String::from("cargo-grout4rust")));
    assert!(names.contains(&String::from("cargo-shuck4rust")));
    assert!(names.contains(&String::from("cargo-stern4rust")));
    assert!(names.contains(&String::from("grout4rust-rules")));
    assert!(names.contains(&String::from("shuck4rust-rules")));
    assert!(names.contains(&String::from("stern4rust-cli")));
    assert!(names.contains(&String::from("stern4rust-core")));
    assert!(names.contains(&String::from("stern4rust-rules")));
    assert!(names.contains(&String::from("xtask")));
}

// Read from the root manifest as written: cargo reports a workspace root for a
// lone package too, and only the TOML says whether it declares `[workspace]`.
#[test]
fn translate_of_this_workspace_says_its_root_declares_a_workspace() {
    // Arrange
    let metadata = MetadataCommand::new()
        .no_deps()
        .exec()
        .expect("cargo metadata");

    // Act
    let workspace = CargoWorkspaceReader::translate(&metadata);

    // Assert
    assert!(workspace.declares_workspace);
    assert_eq!(workspace.packages.len(), 9);
}

// `workspace-dependencies` has never judged a target table, and reading them
// for another rule leaves it so.
#[test]
fn workspace_dependencies_leaves_target_tables_out() {
    // Arrange
    let root = probe_workspace("workspace_targets");

    // Act
    let declared = ManifestResolver::workspace_dependencies(&described(&root.join("Cargo.toml")));

    // Assert
    let declared = declared.expect("the probe is a workspace");
    let names: Vec<&str> = declared
        .iter()
        .map(|dependency| dependency.name())
        .collect();
    assert_eq!(names, ["anyhow"]);
}

// This repository is a workspace and centralises its versions in
// `[workspace.dependencies]`, so there is a root to compare members against and
// the rule has something to report on. It returned `None` while the crate sat
// alone at the root, which is a different codebase rather than a different
// answer.
#[test]
fn workspace_dependencies_of_a_workspace_names_what_the_root_declares() {
    // Arrange
    let workspace = this_workspace();

    // Act
    let declared = ManifestResolver::workspace_dependencies(&workspace);

    // Assert
    let declared = declared.expect("the workspace root declares dependencies");
    let names: Vec<&str> = declared
        .iter()
        .map(|dependency| dependency.name())
        .collect();
    assert!(names.contains(&"syn"));
    assert!(names.contains(&"walkdir"));
}

// What a `[package.<name>]` section is checked against. The workspace rather
// than the scan: a section for a member this run is not looking at is ordinary,
// and only one for a member that does not exist is a typo.
#[test]
fn workspace_package_names_includes_this_crate() {
    // Arrange
    let workspace = this_workspace();

    // Act
    let names = ManifestResolver::workspace_package_names(&workspace);

    // Assert
    assert!(names.contains(&"cargo-stern4rust".to_string()));
}

// Scoping the run must not narrow the answer, or `--package X` would make every
// section for another member look like a typo.
#[test]
fn workspace_package_names_is_unchanged_by_scoping_the_run() {
    // Arrange
    let workspace = this_workspace();
    let scoped =
        ManifestResolver::packages(&workspace, &config_for(&["cargo-stern4rust"])).expect("scoped");

    // Act
    let names = ManifestResolver::workspace_package_names(&workspace);

    // Assert
    assert_eq!(scoped.len(), 1);
    assert_eq!(
        names,
        ManifestResolver::packages(&workspace, &config_for(&[]))
            .expect("unscoped")
            .iter()
            .map(|package| package.name().to_string())
            .collect::<Vec<_>>()
    );
}

// The directory every manifest path in `workspace_dependencies` is stated
// relative to, so the two can be compared. Read from cargo rather than from
// `--manifest-path`, which may name a member of a larger workspace.
// The root is the repository, one directory above this crate, since the crate
// moved into `core/` -- and the command line into `cli/`. Checked by reaching a
// file that only exists under the real root: a bare `Cargo.toml` check would
// pass against `core/` too.
#[test]
fn workspace_root_of_this_crate_is_the_repository_root() {
    // Arrange
    let workspace = this_workspace();

    // Act
    let root = ManifestResolver::workspace_root(&workspace);

    // Assert
    let root = PathBuf::from(root.as_str());
    assert!(root.join("Cargo.toml").exists(), "{root:?}");
    assert!(
        root.join("core").join("src").join("rule.rs").exists(),
        "{root:?}"
    );
    assert!(root.join("xtask").join("Cargo.toml").exists(), "{root:?}");
}
