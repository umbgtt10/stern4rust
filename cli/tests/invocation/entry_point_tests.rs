// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

// The wiring from arguments to a verdict, run against this crate's own tree.
//
// The verdict is a return value rather than a call to exit, which is the only
// reason any of this is reachable from a test at all. Two outcomes have to stay
// tellable apart: a broken rule is a successful run with a finding, while a tool
// that could not run is an Err. Collapsing them would let "I could not read your
// code" reach a gate script as a pass.

use anyhow::Error;
use serde_json::Value;
use serde_json::from_str;
use std::env;
use std::fs;
use std::path::Path;
use std::path::PathBuf;
use stern4rust::reporting::run_outcome::RunOutcome;
use stern4rust::rules::grout_tool::GroutTool;
use stern4rust::rules::shuck_tool::ShuckTool;
use stern4rust::rules::stern_tool::SternTool;
use stern4rust::traits::tool::Tool;
use stern4rust_cli::invocation::entry_point::EntryPoint;

const MISORDERED_TESTS: &str = "#[test]\nfn zeta() {}\n\n#[test]\nfn alpha() {}\n";
const THIS_CRATE: &str = "stern4rust-cli";

fn args_from(parts: &[&str]) -> Vec<String> {
    parts.iter().map(|part| (*part).to_string()).collect()
}

fn config_directory(name: &str, file: &str, contents: &str) -> PathBuf {
    let path = probe_package(name);
    fs::write(path.join(file), contents).expect("write the config");
    path
}

fn header_file(name: &str, contents: &str) -> PathBuf {
    let path = env::temp_dir().join(format!("stern4rust_header_{name}.txt"));
    fs::write(&path, contents).expect("write the header file");
    path
}

// A package with no stern4rust.toml beside it. Tests that need the absence of a
// config cannot point at this repository, because this repository has one.
fn probe_package(name: &str) -> PathBuf {
    let path = env::temp_dir().join(format!("stern4rust_run_{name}"));
    let _ = fs::remove_dir_all(&path);
    fs::create_dir_all(path.join("src")).expect("create the package");
    fs::write(
        path.join("Cargo.toml"),
        "[package]
name = \"probe\"
version = \"0.1.0\"
edition = \"2021\"
",
    )
    .expect("write the manifest");
    fs::write(
        path.join("src/lib.rs"),
        "pub mod widget;
",
    )
    .expect("write the registry");
    fs::write(
        path.join("src/widget.rs"),
        "pub struct Widget;
",
    )
    .expect("write the module");
    path
}

// A package with no stern4rust.toml beside it, declaring the dependencies given.
fn probe_package_declaring(name: &str, dependencies: &str) -> PathBuf {
    let path = probe_package(name);
    fs::write(
        path.join("Cargo.toml"),
        format!(
            "[package]
name = \"probe\"
version = \"0.1.0\"
edition = \"2021\"

{dependencies}"
        ),
    )
    .expect("write the manifest");
    path
}

// Two members, the second reading the first's constants: `LIMIT` from two of
// its files, `PAGE` from one. Whether a constant is shared is a question about
// the workspace, so it is asked here, where a run reads one.
fn probe_reading_workspace(name: &str) -> PathBuf {
    let root = env::temp_dir().join(format!("stern4rust_reading_{name}"));
    let _ = fs::remove_dir_all(&root);
    let files = [
        ("alpha/src/lib.rs", "pub mod limits;\n"),
        (
            "alpha/src/limits.rs",
            "pub const LIMIT: u32 = 3;\npub const PAGE: u32 = 8;\n",
        ),
        ("beta/src/lib.rs", "pub mod pool;\npub mod wire;\n"),
        (
            "beta/src/pool.rs",
            "use alpha::limits::LIMIT;\nuse alpha::limits::PAGE;\n\npub fn size() -> u32 {\n    LIMIT + PAGE\n}\n",
        ),
        (
            "beta/src/wire.rs",
            "use alpha::limits::LIMIT;\n\npub fn frame() -> u32 {\n    LIMIT\n}\n",
        ),
    ];
    for member in ["alpha", "beta"] {
        fs::create_dir_all(root.join(member).join("src")).expect("create the member");
        fs::write(
            root.join(member).join("Cargo.toml"),
            format!("[package]\nname = \"{member}\"\nversion = \"0.1.0\"\nedition = \"2021\"\n"),
        )
        .expect("write the member manifest");
    }
    for (path, contents) in files {
        fs::write(root.join(path), contents).expect("write the source");
    }
    fs::write(
        root.join("Cargo.toml"),
        "[workspace]\nresolver = \"2\"\nmembers = [\"alpha\", \"beta\"]\n",
    )
    .expect("write the workspace manifest");
    root
}

// Two members reading the clock, the root skipping injected-time and `alpha`
// stating its own list -- the way a runtime workspace guards the one core it
// holds.
fn probe_timed_workspace(name: &str) -> PathBuf {
    let root = env::temp_dir().join(format!("stern4rust_timed_{name}"));
    let _ = fs::remove_dir_all(&root);
    for member in ["alpha", "beta"] {
        fs::create_dir_all(root.join(member).join("src")).expect("create the member");
        fs::write(
            root.join(member).join("Cargo.toml"),
            format!("[package]\nname = \"{member}\"\nversion = \"0.1.0\"\nedition = \"2021\"\n"),
        )
        .expect("write the member manifest");
        fs::write(root.join(member).join("src/lib.rs"), "pub mod retry;\n")
            .expect("write the registry");
        fs::write(
            root.join(member).join("src/retry.rs"),
            "pub fn expired(deadline: std::time::Instant) -> bool {\n    std::time::Instant::now() > deadline\n}\n",
        )
        .expect("write the module");
    }
    fs::write(
        root.join("Cargo.toml"),
        "[workspace]\nresolver = \"2\"\nmembers = [\"alpha\", \"beta\"]\n",
    )
    .expect("write the workspace manifest");
    fs::write(
        root.join(GroutTool::CONFIG_FILE),
        "skip = [\"injected-time\"]\n\n[package.alpha]\nskip = []\n",
    )
    .expect("write the config");
    root
}

// Two members whose files have the same package-relative names, each carrying
// the same offence. `src/widget.rs` in `alpha` and `src/widget.rs` in `beta`
// are two different files that render as one string, which is the whole of the
// bug this pins.
fn probe_twin_workspace(name: &str) -> PathBuf {
    let root = env::temp_dir().join(format!("stern4rust_twin_{name}"));
    let _ = fs::remove_dir_all(&root);
    for member in ["alpha", "beta"] {
        fs::create_dir_all(root.join(member).join("src")).expect("create the member");
        fs::write(
            root.join(member).join("Cargo.toml"),
            format!(
                "[package]
name = \"{member}\"
version = \"0.1.0\"
edition = \"2021\"
"
            ),
        )
        .expect("write the member manifest");
        fs::write(
            root.join(member).join("src/lib.rs"),
            "pub mod widget;
",
        )
        .expect("write the registry");
        fs::write(
            root.join(member).join("src/widget.rs"),
            "pub fn widget_count() -> usize {
    0
}
",
        )
        .expect("write the module");
    }
    fs::write(
        root.join("Cargo.toml"),
        "[workspace]
resolver = \"2\"
members = [\"alpha\", \"beta\"]
",
    )
    .expect("write the workspace manifest");
    root
}

// A real workspace, judged whole and judged one member at a time.
//
// Both bugs in the per-package configuration reached a release past a full unit
// suite and nine green gates, because nothing here built a workspace and ran the
// tool the way a person does. 0.9.3 made `--package <member>` an error in any
// repository whose root config had sections; 0.9.4 fixed that and left a scoped
// run reporting a rule as applied and skipped three lines apart. Unit tests on
// the pieces guard the shapes now, but only this reaches the wiring.
fn probe_workspace(name: &str) -> PathBuf {
    let root = env::temp_dir().join(format!("stern4rust_ws_{name}"));
    let _ = fs::remove_dir_all(&root);
    for member in ["alpha", "beta"] {
        fs::create_dir_all(root.join(member).join("src")).expect("create the member");
        fs::write(
            root.join(member).join("Cargo.toml"),
            format!(
                "[package]
name = \"{member}\"
version = \"0.1.0\"
edition = \"2021\"
"
            ),
        )
        .expect("write the member manifest");
        fs::write(
            root.join(member).join("src/lib.rs"),
            "pub mod widget;
",
        )
        .expect("write the registry");
        fs::write(
            root.join(member).join("src/widget.rs"),
            "pub struct Widget;
",
        )
        .expect("write the module");
    }
    fs::write(
        root.join("Cargo.toml"),
        "[workspace]
resolver = \"2\"
members = [\"alpha\", \"beta\"]
",
    )
    .expect("write the workspace manifest");
    // A section for one member only, which is the arrangement both bugs needed.
    fs::write(
        root.join(SternTool::CONFIG_FILE),
        "[package.beta]
skip = [\"test-free-source\"]
",
    )
    .expect("write the config");
    root
}

// A workspace where exactly one member declares a dependency directly instead
// of taking it from the root. The finding is about that member's manifest, and
// there is one of it however many members the workspace has.
fn probe_workspace_with_a_direct_dependency(name: &str, members: usize) -> PathBuf {
    let root = env::temp_dir().join(format!("stern4rust_direct_{name}"));
    let _ = fs::remove_dir_all(&root);
    let names: Vec<String> = (0..members).map(|index| format!("member{index}")).collect();
    for (index, member) in names.iter().enumerate() {
        fs::create_dir_all(root.join(member).join("src")).expect("create the member");
        // Only the first member declares `serde` itself; the rest declare nothing.
        let dependencies = if index == 0 {
            "[dependencies]
serde = { version = \"1\" }
"
        } else {
            ""
        };
        fs::write(
            root.join(member).join("Cargo.toml"),
            format!(
                "[package]
name = \"{member}\"
version = \"0.1.0\"
edition = \"2021\"

{dependencies}"
            ),
        )
        .expect("write the member manifest");
        fs::write(
            root.join(member).join("src/lib.rs"),
            "pub mod widget;
",
        )
        .expect("write the registry");
        fs::write(
            root.join(member).join("src/widget.rs"),
            "pub struct Widget;
",
        )
        .expect("write the module");
    }
    let listed = names
        .iter()
        .map(|member| format!("\"{member}\""))
        .collect::<Vec<_>>()
        .join(", ");
    fs::write(
        root.join("Cargo.toml"),
        format!(
            "[workspace]
resolver = \"2\"
members = [{listed}]
"
        ),
    )
    .expect("write the workspace manifest");
    root
}

// A workspace whose first member repeats a dependency in its dev-dependencies,
// and whose others declare nothing.
fn probe_workspace_with_a_repeated_dev_dependency(name: &str, members: usize) -> PathBuf {
    let root = probe_workspace_with_a_direct_dependency(name, members);
    fs::write(
        root.join("member0/Cargo.toml"),
        "[package]
name = \"member0\"
version = \"0.1.0\"
edition = \"2021\"

[dependencies]
serde = { workspace = true }

[dev-dependencies]
serde = { workspace = true }
",
    )
    .expect("write the member manifest");
    fs::write(
        root.join("Cargo.toml"),
        format!(
            "[workspace]
resolver = \"2\"
members = [{}]

[workspace.dependencies]
serde = \"1\"
",
            (0..members)
                .map(|index| format!("\"member{index}\""))
                .collect::<Vec<_>>()
                .join(", ")
        ),
    )
    .expect("write the workspace manifest");
    root
}

// The invariant both per-package bugs broke, in the shape they broke it: a run
// must never name a rule as skipped that its own roster lists as applied.
//
// 0.9.3 broke it by failing outright; 0.9.5 by folding stand-downs from packages
// the run was not walking into the summary, so `--package alpha` reported a rule
// applied and skipped three lines apart. Nothing caught the second -- the run
// stays perfectly Ok while contradicting itself, and every test asserted on the
// outcome rather than on what was said.
fn report_for(tool: &dyn Tool, root: &Path, package: Option<&str>) -> String {
    let manifest = root.join("Cargo.toml");
    let mut parts = vec![
        "cargo-stern4rust".to_string(),
        "--manifest-path".to_string(),
        manifest.to_string_lossy().into_owned(),
    ];
    if let Some(name) = package {
        parts.push("--package".to_string());
        parts.push(name.to_string());
    }
    EntryPoint::new(tool)
        .run_reporting(args_from(
            &parts.iter().map(String::as_str).collect::<Vec<_>>(),
        ))
        .expect("the run itself should succeed")
        .1
}

fn run_with_header(name: &str, contents: &str) -> RunOutcome {
    let path = header_file(name, contents);
    EntryPoint::new(&SternTool::new("0.0.0"))
        .run(args_from(&[
            "cargo-stern4rust",
            "--manifest-path",
            "Cargo.toml",
            "--package",
            THIS_CRATE,
            "--header-file",
            &path.to_string_lossy(),
        ]))
        .expect("the run itself should succeed")
}

fn run_workspace(root: &Path, package: Option<&str>) -> Result<RunOutcome, Error> {
    let manifest = root.join("Cargo.toml");
    let mut parts = vec![
        "cargo-stern4rust".to_string(),
        "--manifest-path".to_string(),
        manifest.to_string_lossy().into_owned(),
    ];
    if let Some(name) = package {
        parts.push("--package".to_string());
        parts.push(name.to_string());
    }
    EntryPoint::new(&SternTool::new("0.0.0")).run(args_from(
        &parts.iter().map(String::as_str).collect::<Vec<_>>(),
    ))
}

#[test]
fn exit_code_of_a_clean_run_is_zero() {
    // Arrange
    let args = args_from(&[
        "cargo-shuck4rust",
        "shuck4rust",
        "--manifest-path",
        "Cargo.toml",
        "--package",
        THIS_CRATE,
    ]);

    // Act
    let code = EntryPoint::new(&ShuckTool::new("0.0.0")).exit_code(args);

    // Assert
    assert_eq!(code, 0);
}

#[test]
fn exit_code_of_a_run_breaking_a_rule_is_two() {
    // Arrange
    let header = header_file("exit_two", "// Copyright 1999 Someone Else\n");
    let args = args_from(&[
        "cargo-stern4rust",
        "--manifest-path",
        "Cargo.toml",
        "--package",
        THIS_CRATE,
        "--header-file",
        header.to_str().expect("a UTF-8 path"),
        "--rule",
        "header",
    ]);

    // Act
    let code = EntryPoint::new(&SternTool::new("0.0.0")).exit_code(args);

    // Assert
    assert_eq!(code, 2);
}

// A run that could not judge anything is 1, never 2: "I could not read your
// code" must not reach a gate script as "your code broke a rule".
#[test]
fn exit_code_of_a_run_that_could_not_judge_is_one() {
    // Arrange
    let args = args_from(&[
        "cargo-grout4rust",
        "--manifest-path",
        "Cargo.toml",
        "--rule",
        "no-such-rule",
    ]);

    // Act
    let code = EntryPoint::new(&GroutTool::new("0.0.0")).exit_code(args);

    // Assert
    assert_eq!(code, 1);
}

// A typo in a gate script must fail loudly rather than scan nothing and pass.
#[test]
fn run_against_an_unknown_package_is_an_error() {
    // Arrange
    let path = header_file("unknown_package", "// Copyright 2025\n");
    let args = args_from(&[
        "cargo-stern4rust",
        "--manifest-path",
        "Cargo.toml",
        "--package",
        "no-such-package",
        "--header-file",
        &path.to_string_lossy(),
    ]);

    // Act
    let result = EntryPoint::new(&SternTool::new("0.0.0")).run(args);

    // Assert
    assert!(result.is_err());
}

#[test]
fn run_against_this_crate_with_a_header_it_does_not_carry_reports_rules_broken() {
    // Arrange & Act
    let outcome = run_with_header("foreign", "// Copyright 1999 Someone Else\n");

    // Assert
    assert_eq!(outcome, RunOutcome::RulesBroken);
}

// This crate keeps its own rule, so pointing stern4rust at itself with its own
// header is the end-to-end case: it walks, reads and judges every file here.
#[test]
fn run_against_this_crate_with_its_own_header_is_clean() {
    // Arrange & Act
    let outcome = run_with_header(
        "own",
        "// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>\n\
         // Licensed under the MIT License\n\
         // SPDX-License-Identifier: MIT\n",
    );

    // Assert
    assert_eq!(outcome, RunOutcome::Clean);
}

#[test]
fn run_over_a_whole_workspace_with_a_section_succeeds() {
    // Arrange
    let root = probe_workspace("whole");

    // Act
    let result = run_workspace(&root, None);

    // Assert
    assert!(result.is_ok(), "{:?}", result.err());
}

// A section naming no member of the workspace is still an error, which is the
// case the 0.9.4 fix had to keep while letting the two above through.
#[test]
fn run_over_a_workspace_whose_section_names_no_member_is_an_error() {
    // Arrange
    let root = probe_workspace("typo");
    fs::write(
        root.join(SternTool::CONFIG_FILE),
        "[package.gamma]
skip = [\"test-free-source\"]
",
    )
    .expect("write the config");

    // Act
    let result = run_workspace(&root, None);

    // Assert
    let error = result.expect_err("a section naming no member must not pass");
    assert!(format!("{error}").contains("gamma"));
}

// And the whole workspace still names it, because there beta really does stand
// it down -- so the tests above pin scoping rather than the rule vanishing.
#[test]
fn run_over_the_whole_workspace_reports_the_stand_down_its_section_asks_for() {
    // Arrange
    let root = probe_workspace("report_whole");

    // Act
    let report = report_for(&SternTool::new("0.0.0"), &root, None);

    // Assert
    assert!(report.contains("test-free-source (skipped)"), "{report}");
    assert!(report.contains("rules_skipped=1"), "{report}");
}

// Each tool reads its own file beside the manifest and judges with its own
// rules: grout4rust, run over this crate, applies its thirteen and is clean.
#[test]
fn run_reporting_as_grout4rust_applies_its_own_rules() {
    // Arrange
    let args = args_from(&[
        "cargo-grout4rust",
        "grout4rust",
        "--manifest-path",
        "Cargo.toml",
        "--package",
        THIS_CRATE,
        "--format",
        "json",
    ]);

    // Act
    let (outcome, report) = EntryPoint::new(&GroutTool::new("0.0.0"))
        .run_reporting(args)
        .expect("a run");

    // Assert
    let document: Value = from_str(&report).expect("a JSON report");
    assert_eq!(outcome, RunOutcome::Clean);
    assert_eq!(document["rules_applied"].as_array().map(Vec::len), Some(13));
}

// The JSON document is what a gate script reads, and until this test the only
// thing joining the runner to the JSON printer was a line nothing exercised.
// Removing that line passed all 696 tests: the printer had five tests of its
// own and every one of them called the printer directly.
#[test]
fn run_reporting_in_json_carries_a_roster_for_each_package() {
    // Arrange
    let root = probe_workspace("json_rosters");
    let manifest = root.join("Cargo.toml");

    // Act
    let (_, report) = EntryPoint::new(&SternTool::new("0.0.0"))
        .run_reporting(args_from(&[
            "cargo-stern4rust",
            "--manifest-path",
            &manifest.to_string_lossy(),
            "--format",
            "json",
        ]))
        .expect("the run itself should succeed");

    // Assert
    let document: Value = from_str(&report).expect("valid json");
    let packages = document["packages"].as_array().expect("a packages array");
    let named: Vec<&str> = packages
        .iter()
        .filter_map(|package| package["package"].as_str())
        .collect();
    assert_eq!(named, vec!["alpha", "beta"]);
}

// And the detail is the per-package one rather than the run-level aggregate
// repeated, which is the difference a machine reading this needs.
#[test]
fn run_reporting_in_json_names_the_member_that_stood_a_rule_down() {
    // Arrange
    let root = probe_workspace("json_skip");
    let manifest = root.join("Cargo.toml");

    // Act
    let (_, report) = EntryPoint::new(&SternTool::new("0.0.0"))
        .run_reporting(args_from(&[
            "cargo-stern4rust",
            "--manifest-path",
            &manifest.to_string_lossy(),
            "--format",
            "json",
        ]))
        .expect("the run itself should succeed");

    // Assert
    let document: Value = from_str(&report).expect("valid json");
    let beta = document["packages"]
        .as_array()
        .expect("array")
        .iter()
        .find(|package| package["package"] == "beta")
        .expect("beta");
    assert_eq!(beta["rules_skipped"][0], "test-free-source");
    let alpha = document["packages"]
        .as_array()
        .expect("array")
        .iter()
        .find(|package| package["package"] == "alpha")
        .expect("alpha");
    assert_eq!(alpha["rules_skipped"].as_array().expect("array").len(), 0);
}

// `workspace-dependencies` stands down outside a workspace, and this rule must
// not: a single package repeats a dependency as easily as a member does.
#[test]
fn run_reporting_of_a_package_repeating_a_dev_dependency_reports_it_against_its_manifest() {
    // Arrange
    let path = probe_package_declaring(
        "repeated_dev",
        "[dependencies]\nserde = \"1\"\n\n[dev-dependencies]\nserde = \"1\"\n",
    );

    // Act
    let (_, report) = EntryPoint::new(&SternTool::new("0.0.0"))
        .run_reporting(args_from(&[
            "cargo-stern4rust",
            "--manifest-path",
            &path.join("Cargo.toml").to_string_lossy(),
            "--format",
            "json",
            "--rule",
            "distinct-dev-dependencies",
        ]))
        .expect("the run itself should succeed");

    // Assert
    let document: Value = from_str(&report).expect("valid json");
    let offences = document["offences"].as_array().expect("an offences array");
    assert_eq!(offences.len(), 1, "{report}");
    assert_eq!(offences[0]["file"], "Cargo.toml", "{report}");
    assert_eq!(offences[0]["subject"], "serde", "{report}");
}

// The count must not track the member count, which is the shape the bug had.
#[test]
fn run_reporting_over_a_larger_workspace_states_the_same_manifest_finding_once() {
    // Arrange
    let root = probe_workspace_with_a_direct_dependency("larger", 11);
    let manifest = root.join("Cargo.toml");

    // Act
    let (_, report) = EntryPoint::new(&SternTool::new("0.0.0"))
        .run_reporting(args_from(&[
            "cargo-stern4rust",
            "--manifest-path",
            &manifest.to_string_lossy(),
            "--format",
            "json",
            "--rule",
            "workspace-dependencies",
        ]))
        .expect("the run itself should succeed");

    // Assert
    let document: Value = from_str(&report).expect("valid json");
    assert_eq!(document["offences_found"], 1, "{report}");
}

// A constant only a sibling crate reads is shared all the same, and a run
// scoped to one member still counts the readers in the others.
#[test]
fn run_reporting_over_a_workspace_counts_a_sibling_crates_readers() {
    // Arrange
    let root = probe_reading_workspace("sibling");
    let manifest = root.join("Cargo.toml");

    // Act
    let reports: Vec<String> = [None, Some("alpha")]
        .into_iter()
        .map(|package| {
            let mut parts = vec![
                "cargo-stern4rust",
                "--manifest-path",
                manifest.to_str().expect("a utf-8 path"),
                "--format",
                "json",
                "--rule",
                "shared-constants",
            ];
            parts.extend(
                package
                    .map(|name| ["--package", name])
                    .into_iter()
                    .flatten(),
            );
            EntryPoint::new(&SternTool::new("0.0.0"))
                .run_reporting(args_from(&parts))
                .expect("the run itself should succeed")
                .1
        })
        .collect();

    // Assert
    for report in reports {
        let document: Value = from_str(&report).expect("valid json");
        let offences = document["offences"].as_array().expect("an offences array");
        assert_eq!(offences.len(), 1, "{report}");
        assert_eq!(offences[0]["file"], "src/limits.rs", "{report}");
        assert_eq!(
            offences[0]["description"], "`PAGE` is public, and only `beta/src/pool.rs` reads it",
            "{report}"
        );
    }
}

// A runtime workspace skips injected-time at its root, and the core it holds
// takes it back by stating its own list.
#[test]
fn run_reporting_over_a_workspace_skipping_injected_time_judges_the_member_that_takes_it_back() {
    // Arrange
    let root = probe_timed_workspace("guarded");
    let manifest = root.join("Cargo.toml");

    // Act
    let (_, report) = EntryPoint::new(&GroutTool::new("0.0.0"))
        .run_reporting(args_from(&[
            "cargo-grout4rust",
            "--manifest-path",
            &manifest.to_string_lossy(),
            "--format",
            "json",
        ]))
        .expect("the run itself should succeed");

    // Assert
    let document: Value = from_str(&report).expect("valid json");
    let timed: Vec<&Value> = document["offences"]
        .as_array()
        .expect("an offences array")
        .iter()
        .filter(|offence| offence["rule"] == "injected-time")
        .collect();
    assert_eq!(timed.len(), 1, "{report}");
    assert_eq!(timed[0]["subject"], "expired", "{report}");
}

// One member declares it, so the report says so once -- not once per member.
//
// `workspace-dependencies` reads every manifest in the workspace, and the
// registry that asks it is rebuilt for each package, so the same finding was
// stated once per member. Six members, six copies of one offence. Found in
// `etheram-ibft-embassy`, whose 29 members turned 20 real findings into 580.
#[test]
fn run_reporting_over_a_workspace_states_a_manifest_finding_once() {
    // Arrange
    let root = probe_workspace_with_a_direct_dependency("once", 6);
    let manifest = root.join("Cargo.toml");

    // Act
    let (_, report) = EntryPoint::new(&SternTool::new("0.0.0"))
        .run_reporting(args_from(&[
            "cargo-stern4rust",
            "--manifest-path",
            &manifest.to_string_lossy(),
            "--format",
            "json",
            "--rule",
            "workspace-dependencies",
        ]))
        .expect("the run itself should succeed");

    // Assert
    let document: Value = from_str(&report).expect("valid json");
    let offences = document["offences"].as_array().expect("an offences array");
    assert_eq!(offences.len(), 1, "{report}");
    assert_eq!(document["offences_found"], 1);
}

// One member repeats it, so the report says so once, against that member's
// manifest -- the per-package filter `workspace-dependencies` needed from the
// start, applied to the new rule's declarations as well.
#[test]
fn run_reporting_over_a_workspace_states_a_repeated_dev_dependency_once() {
    // Arrange
    let root = probe_workspace_with_a_repeated_dev_dependency("repeated_once", 6);

    // Act
    let (_, report) = EntryPoint::new(&SternTool::new("0.0.0"))
        .run_reporting(args_from(&[
            "cargo-stern4rust",
            "--manifest-path",
            &root.join("Cargo.toml").to_string_lossy(),
            "--format",
            "json",
            "--rule",
            "distinct-dev-dependencies",
        ]))
        .expect("the run itself should succeed");

    // Assert
    let document: Value = from_str(&report).expect("valid json");
    let offences = document["offences"].as_array().expect("an offences array");
    assert_eq!(offences.len(), 1, "{report}");
    assert_eq!(offences[0]["file"], "member0/Cargo.toml", "{report}");
    assert_eq!(document["offences_found"], 1, "{report}");
}

// Two packages, two real files, one string. Deduplicating the report by offence
// content alone collapsed them into one finding and the summary counted one --
// silently, which is the failure this whole tool exists to refuse. Measured on
// `etheram-embassy`: 390 offences reported as 364, across four rules, because
// a 31-member workspace repeats `src/lib.rs` and `tests/all_tests.rs` in every
// member.
#[test]
fn run_reporting_over_twin_members_counts_each_members_offence() {
    // Arrange
    let root = probe_twin_workspace("counts_each");

    // Act
    let report = report_for(&ShuckTool::new("0.0.0"), &root, None);

    // Assert
    let occurrences = report.matches("src/widget.rs").count();
    assert!(
        occurrences >= 2,
        "expected a finding per member, got {occurrences} in {report}"
    );
}

// The same run said as data, so the count is read rather than inferred from
// how many times a path happens to appear in a table.
#[test]
fn run_reporting_over_twin_members_in_json_carries_both_findings() {
    // Arrange
    let root = probe_twin_workspace("json_both");
    let manifest = root.join("Cargo.toml");

    // Act
    let (_, report) = EntryPoint::new(&ShuckTool::new("0.0.0"))
        .run_reporting(args_from(&[
            "cargo-shuck4rust",
            "--manifest-path",
            &manifest.to_string_lossy(),
            "--format",
            "json",
            "--rule",
            "tested-public-api",
        ]))
        .expect("the run itself should succeed");

    // Assert
    let document: Value = from_str(&report).expect("valid json");
    let offences = document["offences"].as_array().expect("an offences array");
    assert_eq!(offences.len(), 2, "{report}");
    assert_eq!(document["offences_found"], 2);
}

// The two printers must not give different pictures, which is the whole of
// ADR-MachineReadableReport.
#[test]
fn run_reporting_with_rules_in_json_carries_the_same_rules_as_the_text() {
    // Arrange & Act
    let (_, report) = EntryPoint::new(&SternTool::new("0.0.0"))
        .run_reporting(args_from(&[
            "cargo-stern4rust",
            "--manifest-path",
            "Cargo.toml",
            "--rules",
            "--format",
            "json",
        ]))
        .expect("listing the rules should succeed");

    // Assert
    let parsed: Value = from_str(&report).expect("valid json");
    let rules = parsed["rules"].as_array().expect("a rules array");
    assert_eq!(rules.len(), 21);
    assert!(rules.iter().all(|entry| {
        !entry["name"].as_str().unwrap_or_default().is_empty()
            && !entry["breaks"].as_str().unwrap_or_default().is_empty()
            && !entry["instead"].as_str().unwrap_or_default().is_empty()
    }));
}

// --rules answers without scanning anything, so it works in a checkout with no
// manifest worth reading and cannot fail the way a run can.
#[test]
fn run_reporting_with_rules_lists_every_rule_with_an_example_and_a_remedy() {
    // Arrange & Act
    let (outcome, report) = EntryPoint::new(&SternTool::new("0.0.0"))
        .run_reporting(args_from(&[
            "cargo-stern4rust",
            "--manifest-path",
            "Cargo.toml",
            "--rules",
        ]))
        .expect("listing the rules should succeed");

    // Assert
    assert_eq!(outcome, RunOutcome::Clean);
    assert!(report.contains("ordered-imports"), "{report}");
    assert!(
        report.contains("Imports in src/ run in alphabetic order."),
        "{report}"
    );
    assert!(report.contains("use zzz::Zed;"), "{report}");
}

#[test]
fn run_reporting_with_rules_names_every_rule_the_registry_holds() {
    // Arrange
    let tools: [(&dyn Tool, &[&str]); 3] = [
        (
            &SternTool::new("0.0.0"),
            &[
                "readable-source",
                "declared-by-name",
                "directory-file-count",
                "directory-subfolder-count",
                "imported-paths",
                "module-registry",
                "named-subject",
                "ordered-imports",
                "paired-test-file",
                "registry-completeness",
                "spdx-matches-manifest",
                "test-file-name-postfix",
                "test-free-source",
                "tests-layout",
                "workspace-dependencies",
                "header",
            ],
        ),
        (
            &GroutTool::new("0.0.0"),
            &[
                "readable-source",
                "owned-functions",
                "pure-traits",
                "single-implemented-type",
            ],
        ),
        (
            &ShuckTool::new("0.0.0"),
            &[
                "readable-source",
                "arrange-act-assert",
                "test-file-structure",
                "test-naming",
                "tested-public-api",
            ],
        ),
    ];

    // Act
    let missing: Vec<&str> = tools
        .iter()
        .flat_map(|(tool, expected)| {
            let (_, report) = EntryPoint::new(*tool)
                .run_reporting(args_from(&[
                    "cargo-stern4rust",
                    "--manifest-path",
                    "Cargo.toml",
                    "--rules",
                ]))
                .expect("listing the rules should succeed");
            expected
                .iter()
                .copied()
                .filter(move |name| !report.contains(name))
        })
        .collect();

    // Assert
    assert!(missing.is_empty(), "missing: {missing:?}");
}

#[test]
fn run_scoped_to_a_member_never_names_an_applied_rule_as_skipped() {
    // Arrange
    let root = probe_workspace("report_agree");

    // Act
    let report = report_for(&SternTool::new("0.0.0"), &root, Some("alpha"));

    // Assert
    let applied = report
        .lines()
        .find(|line| line.trim_start().starts_with("applied:"))
        .expect("a roster");
    assert!(applied.contains("test-free-source"), "{report}");
    assert!(!report.contains("test-free-source (skipped)"), "{report}");
}

#[test]
fn run_scoped_to_a_member_without_a_section_reports_nothing_skipped() {
    // Arrange
    let root = probe_workspace("report_alpha");

    // Act
    let report = report_for(&SternTool::new("0.0.0"), &root, Some("alpha"));

    // Assert
    assert!(
        !report.contains("(skipped)"),
        "alpha has no section, so nothing was stood down:\n{report}"
    );
    assert!(report.contains("rules_skipped=0"), "{report}");
}

// The 0.9.3 failure, in the invocation that hit it: scoping to the member with
// no section left the section for the other one looking like a typo.
#[test]
fn run_scoped_to_a_member_without_a_section_succeeds() {
    // Arrange
    let root = probe_workspace("scoped_alpha");

    // Act
    let result = run_workspace(&root, Some("alpha"));

    // Assert
    assert!(
        result.is_ok(),
        "a section for another member must not fail this run: {:?}",
        result.err()
    );
}

#[test]
fn run_scoped_to_the_member_that_has_the_section_succeeds() {
    // Arrange
    let root = probe_workspace("scoped_beta");

    // Act
    let result = run_workspace(&root, Some("beta"));

    // Assert
    assert!(result.is_ok(), "{:?}", result.err());
}

#[test]
fn run_scoped_to_the_member_with_a_section_reports_its_own_stand_down() {
    // Arrange
    let root = probe_workspace("report_beta");

    // Act
    let report = report_for(&SternTool::new("0.0.0"), &root, Some("beta"));

    // Assert
    assert!(report.contains("test-free-source (skipped)"), "{report}");
    assert!(report.contains("rules_skipped=1"), "{report}");
}

// A switch that quietly matched nothing would look exactly like a switch that
// worked, which is the whole reason this is an error rather than a no-op.
// The end-to-end proof that an exclusion removes files from judgement rather
// than merely from the report: the same run that reports offences against a
// header this crate does not carry finds nothing once every file is excluded.
// A repository states its settings once instead of at every invocation, and
// the report names the file so the switches in force are not invisible.
#[test]
fn run_with_a_config_file_applies_its_settings() {
    // Arrange
    let path = config_directory(
        "applies",
        SternTool::CONFIG_FILE,
        "rules = [\"tests-layout\"]
",
    );

    // Act
    let outcome = EntryPoint::new(&SternTool::new("0.0.0"))
        .run(args_from(&[
            "cargo-stern4rust",
            "--manifest-path",
            &path.join("Cargo.toml").to_string_lossy(),
        ]))
        .expect("the run itself should succeed");

    // Assert
    assert_eq!(outcome, RunOutcome::Clean);
}

// The whole point of a baseline, end to end: a run that failed passes once its
// offences are recorded, and fails again the moment a new one appears.
#[test]
fn run_with_a_written_baseline_forgives_the_old_and_still_fails_on_the_new() {
    // Arrange
    let path = config_directory(
        "baseline",
        SternTool::CONFIG_FILE,
        "rules = [\"imported-paths\"]
",
    );
    let widget = path.join("src/widget.rs");
    fs::write(
        &widget,
        "pub struct W;
impl W { pub fn go() { let _ = std::env::args(); } }
",
    )
    .expect("write the offence");
    let manifest = path.join("Cargo.toml").to_string_lossy().to_string();
    let judge = || {
        EntryPoint::new(&SternTool::new("0.0.0"))
            .run(args_from(&[
                "cargo-stern4rust",
                "--manifest-path",
                &manifest,
            ]))
            .expect("the run itself should succeed")
    };
    assert_eq!(
        judge(),
        RunOutcome::RulesBroken,
        "the offence should be seen"
    );

    // Act
    EntryPoint::new(&SternTool::new("0.0.0"))
        .run(args_from(&[
            "cargo-stern4rust",
            "--manifest-path",
            &manifest,
            "--write-baseline",
        ]))
        .expect("writing the baseline should succeed");

    // Assert
    assert_eq!(
        judge(),
        RunOutcome::Clean,
        "the recorded offence is forgiven"
    );
    fs::write(
        &widget,
        "pub struct W;
impl W { pub fn go() { let _ = std::env::args(); let _ = std::env::vars(); } }
",
    )
    .expect("introduce a new offence");
    assert_eq!(
        judge(),
        RunOutcome::RulesBroken,
        "a new offence still fails"
    );
}

#[test]
fn run_with_an_exclusion_covering_every_file_finds_nothing_to_judge() {
    // Arrange
    let path = header_file(
        "excluded",
        "// nobody carries this header
",
    );

    // Act
    let outcome = EntryPoint::new(&SternTool::new("0.0.0"))
        .run(args_from(&[
            "cargo-stern4rust",
            "--manifest-path",
            "Cargo.toml",
            "--package",
            THIS_CRATE,
            "--header-file",
            &path.to_string_lossy(),
            "--exclude",
            "**/*.rs",
        ]))
        .expect("the run itself should succeed");

    // Assert
    assert_eq!(outcome, RunOutcome::Clean);
}

// A file that exists and cannot be understood must not be treated as absent:
// running as though it were would apply a configuration nobody chose.
#[test]
fn run_with_an_invalid_config_file_is_an_error() {
    // Arrange
    let path = config_directory(
        "invalid",
        SternTool::CONFIG_FILE,
        "rules = 7
",
    );

    // Act
    let outcome = EntryPoint::new(&SternTool::new("0.0.0")).run(args_from(&[
        "cargo-stern4rust",
        "--manifest-path",
        &path.join("Cargo.toml").to_string_lossy(),
    ]));

    // Assert
    assert!(outcome.is_err());
}

#[test]
fn run_with_an_unknown_rule_name_is_an_error() {
    // Arrange
    let args = args_from(&[
        "cargo-stern4rust",
        "--manifest-path",
        "Cargo.toml",
        "--skip",
        "test-file-strucutre",
    ]);

    // Act
    let result = EntryPoint::new(&SternTool::new("0.0.0")).run(args);

    // Assert
    assert!(result.is_err());
}

#[test]
fn run_with_an_unreadable_header_file_is_an_error() {
    // Arrange
    let absent = env::temp_dir().join("stern4rust_header_absent.txt");
    let _ = fs::remove_file(&absent);
    let args = args_from(&[
        "cargo-stern4rust",
        "--manifest-path",
        "Cargo.toml",
        "--header-file",
        &absent.to_string_lossy(),
    ]);

    // Act
    let result = EntryPoint::new(&SternTool::new("0.0.0")).run(args);

    // Assert
    assert!(result.is_err());
}

// Asking for a rule by name and getting an empty run is worse than not asking:
// the registry's usual habit of leaving an unconfigurable rule out silently is
// right for an omission and wrong for a request.
// An unusable pattern is a 1, not a silent run that excludes nothing: a gate
// whose exclude glob has a typo would otherwise judge the tree it was told to
// leave alone and report offences nobody asked about.
#[test]
fn run_with_an_unusable_exclude_pattern_is_an_error() {
    // Arrange & Act
    let outcome = EntryPoint::new(&SternTool::new("0.0.0")).run(args_from(&[
        "cargo-stern4rust",
        "--manifest-path",
        "Cargo.toml",
        "--package",
        THIS_CRATE,
        "--exclude",
        "fixture/[",
    ]));

    // Assert
    assert!(outcome.is_err());
}

// Naming one rule makes the selection a whitelist, and a fixer is answerable to
// the selection like the checks are.
#[test]
fn run_with_fix_and_another_rule_selected_leaves_the_tests_untouched() {
    // Arrange
    let path = probe_package("fix_other_rule");
    fs::create_dir_all(path.join("tests")).expect("create the tests");
    fs::write(path.join("tests/widget_tests.rs"), MISORDERED_TESTS).expect("write the tests");

    // Act
    EntryPoint::new(&SternTool::new("0.0.0"))
        .run(args_from(&[
            "cargo-stern4rust",
            "--manifest-path",
            &path.join("Cargo.toml").to_string_lossy(),
            "--rule",
            "leading-constants",
            "--fix",
        ]))
        .expect("the run itself should succeed");

    // Assert
    let after = fs::read_to_string(path.join("tests/widget_tests.rs")).expect("read the tests");
    assert_eq!(after, MISORDERED_TESTS);
}

// A fixer must never edit a file no rule governs, and a rule a package skips
// governs nothing in it.
#[test]
fn run_with_fix_leaves_a_package_that_skips_leading_constants_untouched() {
    // Arrange
    let path = config_directory(
        "fix_skipped",
        SternTool::CONFIG_FILE,
        "skip = [\"leading-constants\"]\n",
    );
    let misplaced = "pub struct Widget;\n\nconst LIMIT: u8 = 3;\n";
    fs::write(path.join("src/widget.rs"), misplaced).expect("write the module");

    // Act
    EntryPoint::new(&SternTool::new("0.0.0"))
        .run(args_from(&[
            "cargo-stern4rust",
            "--manifest-path",
            &path.join("Cargo.toml").to_string_lossy(),
            "--fix",
        ]))
        .expect("the run itself should succeed");

    // Assert
    let after = fs::read_to_string(path.join("src/widget.rs")).expect("read the module");
    assert_eq!(after, misplaced);
}

#[test]
fn run_with_fix_leaves_the_tests_of_a_package_that_skips_test_file_structure_untouched() {
    // Arrange
    let path = config_directory(
        "fix_tests_skipped",
        ShuckTool::CONFIG_FILE,
        "skip = [\"test-file-structure\"]\n",
    );
    fs::create_dir_all(path.join("tests")).expect("create the tests");
    fs::write(path.join("tests/widget_tests.rs"), MISORDERED_TESTS).expect("write the tests");

    // Act
    EntryPoint::new(&ShuckTool::new("0.0.0"))
        .run(args_from(&[
            "cargo-shuck4rust",
            "--manifest-path",
            &path.join("Cargo.toml").to_string_lossy(),
            "--fix",
        ]))
        .expect("the run itself should succeed");

    // Assert
    let after = fs::read_to_string(path.join("tests/widget_tests.rs")).expect("read the tests");
    assert_eq!(after, MISORDERED_TESTS);
}

#[test]
fn run_with_fix_moves_a_misplaced_constant_and_counts_the_file() {
    // Arrange
    let path = config_directory(
        "fix_constants",
        SternTool::CONFIG_FILE,
        "rules = [\"leading-constants\"]\n",
    );
    fs::write(
        path.join("src/widget.rs"),
        "pub struct Widget;\n\nconst LIMIT: u8 = 3;\n",
    )
    .expect("write the module");

    // Act
    let (outcome, report) = EntryPoint::new(&SternTool::new("0.0.0"))
        .run_reporting(args_from(&[
            "cargo-stern4rust",
            "--manifest-path",
            &path.join("Cargo.toml").to_string_lossy(),
            "--fix",
        ]))
        .expect("the run itself should succeed");

    // Assert
    let after = fs::read_to_string(path.join("src/widget.rs")).expect("read the module");
    assert_eq!(after, "const LIMIT: u8 = 3;\n\npub struct Widget;\n");
    assert_eq!(outcome, RunOutcome::Clean);
    assert!(report.contains("fixed=1"), "got {report}");
}

#[test]
fn run_with_fix_reorders_the_tests_of_a_package_that_applies_test_file_structure() {
    // Arrange
    let path = config_directory(
        "fix_tests_applied",
        ShuckTool::CONFIG_FILE,
        "rules = [\"test-file-structure\"]\n",
    );
    fs::create_dir_all(path.join("tests")).expect("create the tests");
    fs::write(path.join("tests/widget_tests.rs"), MISORDERED_TESTS).expect("write the tests");

    // Act
    EntryPoint::new(&ShuckTool::new("0.0.0"))
        .run(args_from(&[
            "cargo-shuck4rust",
            "--manifest-path",
            &path.join("Cargo.toml").to_string_lossy(),
            "--fix",
        ]))
        .expect("the run itself should succeed");

    // Assert
    let after = fs::read_to_string(path.join("tests/widget_tests.rs")).expect("read the tests");
    assert_eq!(after, "#[test]\nfn alpha() {}\n\n#[test]\nfn zeta() {}\n");
}

#[test]
fn run_with_the_header_rule_selected_but_no_header_file_is_an_error() {
    // Arrange -- a package with nothing to supply the header. Pointing at this
    // repository would not do: its own stern4rust.toml names a header file, so
    // the rule would run and the test would pass for the wrong reason.
    let path = probe_package("header_rule_with_no_header_file");
    let args = args_from(&[
        "cargo-stern4rust",
        "--manifest-path",
        path.join("Cargo.toml").to_str().expect("manifest path"),
        "--rule",
        "header",
    ]);

    // Act
    let result = EntryPoint::new(&SternTool::new("0.0.0")).run(args);

    // Assert
    assert!(result.is_err());
}

// Without --header-file the header rule cannot hold, but the structure rule
// needs nothing and still does. A tool that reported "all rules satisfied"
// having checked nothing would be worse than one that says so, which is why the
// registry leaves an unconfigurable rule out rather than registering it silent.
#[test]
fn run_without_a_header_file_still_applies_the_rules_that_need_no_configuration() {
    // Arrange
    let args = args_from(&["cargo-stern4rust", "--manifest-path", "Cargo.toml"]);

    // Act
    let result = EntryPoint::new(&SternTool::new("0.0.0")).run(args);

    // Assert
    assert!(result.is_ok());
}
