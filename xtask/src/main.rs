// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use serge4rust::crap::crap_report_parser::CrapReportParser;
use serge4rust::gates::boundary::boundary_rule::BoundaryRule;
use serge4rust::gates::boundary::crate_root_attributes::CrateRootAttributes;
use serge4rust::gates::boundary::disk_source_files::DiskSourceFiles;
use serge4rust::gates::boundary::package_dependencies::PackageDependencies;
use serge4rust::gates::boundary_gate::BoundaryGate;
use serge4rust::gates::crap_gate::CrapGate;
use serge4rust::gates::deny_gate::DenyGate;
use serge4rust::gates::dry_gate::DryGate;
use serge4rust::gates::gate::Gate;
use serge4rust::gates::iceberg_gate::IcebergGate;
use serge4rust::gates::mudball_gate::MudballGate;
use serge4rust::gates::octopus_gate::OctopusGate;
use serge4rust::gates::shear_gate::ShearGate;
use serge4rust::gates::stage::Stage;
use serge4rust::gates::twin_gate::TwinGate;
use serge4rust::process::system_command_runner::SystemCommandRunner;
use serge4rust::scores::scoring_hook::ScoringHook;
use std::env::args;
use std::path::Path;
use std::path::PathBuf;
use std::process::ExitCode;
use xtask::gates::stern_self_gate::SternSelfGate;

const CLI_PACKAGE: &str = "stern4rust-cli";
const CORE_DIRECTORY: &str = "core";
const CORE_PACKAGE: &str = "stern4rust-core";
const RULES_PACKAGES: [&str; 3] = ["stern4rust-rules", "grout4rust-rules", "shuck4rust-rules"];
const TOOL_PACKAGES: [&str; 3] = ["cargo-stern4rust", "cargo-grout4rust", "cargo-shuck4rust"];
const XTASK_PACKAGE: &str = "xtask";
const ALLOWED_CRATES: [&str; 4] = ["globset", "proc-macro2", "quote", "syn"];
const DRY_EXCLUDES: [&[&str]; 6] = [
    &["xtask"],
    &["core", "tests"],
    &["cli", "tests"],
    &["rules", "stern", "tests"],
    &["rules", "grout", "tests"],
    &["rules", "shuck", "tests"],
];
// The engine and the three rules crates, each with its directory: the four
// crates that hold rules, and the four that stay free of technology.
const TECHNOLOGY_FREE: [(&str, &[&str]); 4] = [
    (CORE_PACKAGE, &["core"]),
    ("stern4rust-rules", &["rules", "stern"]),
    ("grout4rust-rules", &["rules", "grout"]),
    ("shuck4rust-rules", &["rules", "shuck"]),
];
const FORBIDDEN_MODULES: [&str; 6] = [
    "std::env",
    "std::fs",
    "std::io",
    "std::net",
    "std::os",
    "std::process",
];
const FORBIDDEN_MACROS: [&str; 5] = ["dbg", "eprint", "eprintln", "print", "println"];
const REQUIRED_ATTRIBUTES: [&str; 2] = ["no_std", "forbid(unsafe_code)"];
const FORBIDDEN_METHODS: [&str; 10] = [
    "canonicalize",
    "exists",
    "is_dir",
    "is_file",
    "is_symlink",
    "metadata",
    "read_dir",
    "read_link",
    "symlink_metadata",
    "try_exists",
];
const CRAP_THRESHOLD: &str = "15";
const ICEBERG_THRESHOLD: &str = "20";
const DRY_BASELINE: &str = "dry4rust-baseline.json";
const DRY_MIN_NODES: &str = "25";
const DENY_FETCH_ATTEMPTS: usize = 3;

// Reading the real process argv and wiring the concrete runner are the two
// things no test can reach, so they are all this binary does.
fn main() -> ExitCode {
    match args().nth(1).as_deref() {
        Some("stage2") => run_stage2(),
        Some("grip-braintax") => run_grip_braintax(),
        _ => {
            eprintln!("usage: cargo xtask <stage2|grip-braintax>");
            ExitCode::FAILURE
        }
    }
}

// core's grip and braintax as the commit stages it, written into the commit
// message whose file the commit-msg hook is handed -- or printed, given none.
// core is the one crate scored, at the workspace's root, so its block holds
// core's row alone.
fn run_grip_braintax() -> ExitCode {
    let runner = SystemCommandRunner::new();
    match ScoringHook::single_crate(&runner, String::from(CORE_DIRECTORY)).run(args().nth(2)) {
        Ok(()) => ExitCode::SUCCESS,
        Err(reason) => {
            eprintln!("\nFailed: {reason}");
            ExitCode::FAILURE
        }
    }
}

fn run_stage2() -> ExitCode {
    let manifest_path = workspace_manifest_path();
    let runner = SystemCommandRunner::new();
    let parser = CrapReportParser::new();

    // First: the engine and the three rules crates stay free of technology --
    // only their allowed crates in their manifests (a rules crate may take the
    // engine as well), `no_std` and `forbid(unsafe_code)` on their roots, and
    // no file system, process, environment or stdout in their tests -- so
    // mutation testing them needs nothing but their own tests. A breach is fixed
    // by moving code into cli, which changes what every later gate, the
    // own-rules gates included, measures; and it costs a second each.
    let root = workspace_root();
    let sources = DiskSourceFiles::new();
    let dependencies = PackageDependencies::new();
    let attributes = CrateRootAttributes::new();
    let boundaries: Vec<BoundaryGate> = TECHNOLOGY_FREE
        .iter()
        .map(|(package, directory)| {
            let crate_directory = below(&root, directory);
            BoundaryGate::new(
                &runner,
                &sources,
                &dependencies,
                &attributes,
                manifest_path.clone(),
                BoundaryRule {
                    package: String::from(*package),
                    source_dirs: vec![crate_directory.join("src"), crate_directory.join("tests")],
                    allowed_crates: ALLOWED_CRATES
                        .into_iter()
                        .chain((*package != CORE_PACKAGE).then_some(CORE_PACKAGE))
                        .map(String::from)
                        .collect(),
                    crate_root: crate_directory.join("src").join("lib.rs"),
                    required_attributes: REQUIRED_ATTRIBUTES.map(String::from).to_vec(),
                    forbidden_modules: FORBIDDEN_MODULES.map(String::from).to_vec(),
                    forbidden_macros: FORBIDDEN_MACROS.map(String::from).to_vec(),
                    forbidden_methods: FORBIDDEN_METHODS.map(String::from).to_vec(),
                },
            )
        })
        .collect();

    // Every member. The house rules reach xtask as well, so the crate that runs
    // the gates is held to the rules it exists to enforce.
    let every: Vec<String> = [CORE_PACKAGE, CLI_PACKAGE]
        .into_iter()
        .chain(RULES_PACKAGES)
        .chain(TOOL_PACKAGES)
        .chain([XTASK_PACKAGE])
        .map(String::from)
        .collect();

    // Second, behind the boundary and ahead of the rest: each tool, built from
    // this checkout, over every member -- stern4rust first, grout4rust, then
    // shuck4rust. stern4rust's corrections are renames, file moves and
    // directory splits, so a layout it is about to reject is one the others
    // would have measured for nothing -- the same reason every sibling
    // repository runs it ahead of the rest.
    let own: Vec<SternSelfGate> = TOOL_PACKAGES
        .iter()
        .map(|tool| {
            SternSelfGate::new(
                &runner,
                String::from(*tool),
                manifest_path.clone(),
                every.clone(),
            )
        })
        .collect();

    // Third: every declared dependency used, in the section that uses it. Its
    // corrections edit manifests only, so they move nothing the gates behind it
    // measure, and it costs a second.
    let shear = ShearGate::new(&runner, manifest_path.clone());
    // Fourth: no struct holding injected collaborators writes two of them on
    // one path in more methods, or tangles them more, than a threshold or
    // octopus4rust-baseline.json allows. Ahead of mudball4rust, for the own
    // rules' reason: its corrections move methods and create files, which the
    // folder rule then measures.
    let octopus = OctopusGate::new(&runner, manifest_path.clone());
    // Fifth: every import between a crate's files, and every dependency between
    // the workspace's crates, one DAG that follows the folder tree. Its
    // corrections move files between folders, which changes what the gates
    // behind it measure.
    let mudball = MudballGate::new(&runner, manifest_path.clone());
    // Last in stage 2: its advisories change without the code changing (see DenyGate).
    let deny = DenyGate::new(&runner, manifest_path.clone(), DENY_FETCH_ATTEMPTS);

    // Sixth, for the same reason stern4rust runs early: removing a duplicate
    // moves code between files, which changes what the three behind it measure.
    // One run over both published crates' sources, so a copy from one into the
    // other is seen -- tests repeat their arrangement by design, and xtask is not
    // published -- against a baseline of what was already duplicated when the
    // gate arrived, so it fails on what a change adds. The floor leaves out units
    // whose body is a single call -- the accessors every rule must write and a
    // `check` that hands its two halves to `SourceItems` -- whose sameness is the
    // `Rule` trait's, not a copy; a rule set that is open by design would grow
    // those groups with every rule added.
    let dry = DryGate::excluding(
        &runner,
        root.to_string_lossy().into_owned(),
        DRY_EXCLUDES
            .iter()
            .map(|exclude| below(&root, exclude).to_string_lossy().into_owned())
            .collect(),
        root.join(DRY_BASELINE).to_string_lossy().into_owned(),
        String::from(DRY_MIN_NODES),
    );

    // The published crates only. CRAP scores functions against their coverage,
    // and the measuring gates are the tool's own bill rather than xtask's.
    let published: Vec<String> = [CORE_PACKAGE, CLI_PACKAGE]
        .into_iter()
        .chain(RULES_PACKAGES)
        .chain(TOOL_PACKAGES)
        .map(String::from)
        .collect();

    let crap = CrapGate::new(
        &runner,
        &parser,
        manifest_path.clone(),
        published.clone(),
        String::from(CRAP_THRESHOLD),
    );
    let twin = TwinGate::new(&runner, manifest_path.clone(), published.clone());
    let iceberg = IcebergGate::new(
        &runner,
        manifest_path,
        published,
        String::from(ICEBERG_THRESHOLD),
    );

    let gates: Vec<&dyn Gate> = boundaries
        .iter()
        .map(|gate| gate as &dyn Gate)
        .chain(own.iter().map(|gate| gate as &dyn Gate))
        .chain([
            &shear as &dyn Gate,
            &octopus,
            &mudball,
            &dry,
            &crap,
            &twin,
            &iceberg,
            &deny,
        ])
        .collect();

    match Stage::new(gates).run() {
        Ok(()) => {
            println!("\nstern4rust Stage 2 passed!");
            ExitCode::SUCCESS
        }
        Err(reason) => {
            eprintln!("\nFailed: {reason}");
            ExitCode::FAILURE
        }
    }
}

fn workspace_manifest_path() -> String {
    workspace_root()
        .join("Cargo.toml")
        .to_string_lossy()
        .into_owned()
}

// Joined a component at a time, so the path carries the platform's separator
// throughout -- dry4rust matches its exclusions as text.
fn below(root: &Path, components: &[&str]) -> PathBuf {
    components
        .iter()
        .fold(root.to_path_buf(), |path, component| path.join(component))
}

fn workspace_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("xtask lives one directory below the workspace root")
        .to_path_buf()
}
