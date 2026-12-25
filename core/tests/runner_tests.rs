// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

// The wiring from an invocation to a verdict, against a workspace held in
// memory: no cargo, no disk, no stdout. What the real ones do is the command
// line's to test.
//
// The verdict is a return value rather than a call to exit, which is the only
// reason any of this is reachable from a test at all. Two outcomes have to stay
// tellable apart: a broken rule is a successful run with a finding, while a run
// that could not judge anything is an Err.
//
// The tool is a probe: its rules report what the runner handed them -- the
// licence, the dependencies, the limits, the package's root, the workspace's
// files, the data traits -- so these tests judge the runner and nothing else.
// What a real rule makes of what it is handed is its own tool's to test.

use crate::support::capturing_report_renderer::CapturingReportRenderer;
use crate::support::in_memory_baseline_store::InMemoryBaselineStore;
use crate::support::in_memory_config_source::InMemoryConfigSource;
use crate::support::in_memory_source_tree::InMemorySourceTree;
use crate::support::in_memory_source_tree::path_of;
use crate::support::in_memory_workspace_reader::InMemoryWorkspaceReader;
use crate::support::in_memory_workspace_reader::workspace_of;
use crate::support::probe_tool::ProbeTool;
use crate::support::summary_report_renderer::SummaryReportRenderer;
use std::collections::BTreeMap;
use stern4rust::finding::model::manifest_dependency::ManifestDependency;
use stern4rust::reporting::offence_threshold::OffenceThreshold;
use stern4rust::reporting::run_outcome::RunOutcome;
use stern4rust::reporting::run_report::RunReport;
use stern4rust::runner::Runner;
use stern4rust::settings::config_file::ConfigFile;
use stern4rust::settings::invocation::Invocation;
use stern4rust::settings::package_config::PackageConfig;
use stern4rust::settings::run_failure::RunFailure;
use stern4rust::settings::setting::Setting;
use stern4rust::tool::Tool;

const HEADER: &str = "/repo/docs/header.txt";

// The rules each offence of a report broke, in report order.
fn broken(report: &RunReport) -> Vec<&'static str> {
    report
        .offences
        .iter()
        .map(|offence| offence.rule())
        .collect()
}

// What one probe rule was handed, a package at a time, in report order.
fn described(report: &RunReport, rule: &str) -> Vec<String> {
    report
        .offences
        .iter()
        .filter(|offence| offence.rule() == rule)
        .map(|offence| offence.description().to_string())
        .collect()
}

fn header_run(rules: &[&str]) -> Invocation {
    Invocation {
        header_file: Some(path_of(HEADER)),
        ..run_of(rules)
    }
}

// A probe reading every owned setting, as stern4rust and grout4rust do between
// them, so nothing a test writes is refused unless the test says so.
fn probe() -> ProbeTool {
    ProbeTool::new(vec![
        Setting::DataTraits,
        Setting::HeaderFile,
        Setting::MaxFilesPerDirectory,
        Setting::MaxSubfoldersPerDirectory,
    ])
}

// The report of a run, kept whole rather than summarised.
fn report_of(
    tool: &dyn Tool,
    workspace: &InMemoryWorkspaceReader,
    tree: &InMemorySourceTree,
    config: &InMemoryConfigSource,
    invocation: &Invocation,
) -> RunReport {
    let renderer = CapturingReportRenderer::default();
    Runner::new(
        workspace,
        tree,
        config,
        &InMemoryBaselineStore::new(),
        &renderer,
        tool,
    )
    .run(invocation)
    .expect("a run");
    renderer.captured()
}

fn run(
    tool: &dyn Tool,
    workspace: &InMemoryWorkspaceReader,
    tree: &InMemorySourceTree,
    config: &InMemoryConfigSource,
    baselines: &InMemoryBaselineStore,
    invocation: &Invocation,
) -> Result<(RunOutcome, String), RunFailure> {
    Runner::new(
        workspace,
        tree,
        config,
        baselines,
        &SummaryReportRenderer,
        tool,
    )
    .run(invocation)
}

fn run_of(rules: &[&str]) -> Invocation {
    Invocation {
        manifest_directory: path_of("/repo"),
        rules: rules.iter().map(|rule| (*rule).to_string()).collect(),
        ..Invocation::default()
    }
}

fn tree() -> InMemorySourceTree {
    InMemorySourceTree::new()
        .with_file(HEADER, "// H\n")
        .with_file("/repo/alpha/src/lib.rs", "pub fn f() {}\n")
}

fn workspace() -> InMemoryWorkspaceReader {
    InMemoryWorkspaceReader::new(workspace_of("/repo", &["alpha"]))
}

// A workspace of alpha and beta, alpha declaring these dependencies.
fn workspace_declaring(declared: Vec<ManifestDependency>) -> InMemoryWorkspaceReader {
    let mut description = workspace_of("/repo", &["alpha", "beta"]);
    description.packages[0].declared = declared;
    InMemoryWorkspaceReader::new(description)
}

#[test]
fn run_hands_each_package_its_manifest_licence() {
    // Arrange & Act
    let report = report_of(
        &probe(),
        &workspace(),
        &tree(),
        &InMemoryConfigSource::absent(),
        &run_of(&["licence"]),
    );

    // Assert
    assert_eq!(described(&report, "licence"), ["MIT"]);
}

#[test]
fn run_hands_each_package_its_root_within_the_workspace() {
    // Arrange & Act
    let report = report_of(
        &probe(),
        &workspace_declaring(Vec::new()),
        &tree(),
        &InMemoryConfigSource::absent(),
        &run_of(&["package-root"]),
    );

    // Assert
    assert_eq!(described(&report, "package-root"), ["alpha", "beta"]);
}

// Each package its own share, worked out from the manifest the package's walk
// is answerable for: beta declares nothing, so its rule is handed nothing.
#[test]
fn run_hands_each_package_the_dependencies_its_manifest_declares() {
    // Arrange
    let workspace = workspace_declaring(vec![
        ManifestDependency::new("alpha/Cargo.toml", "serde", "dependencies", true),
        ManifestDependency::new("alpha/Cargo.toml", "serde", "dev-dependencies", true),
    ]);

    // Act
    let report = report_of(
        &probe(),
        &workspace,
        &tree(),
        &InMemoryConfigSource::absent(),
        &run_of(&["declared"]),
    );

    // Assert
    assert_eq!(
        described(&report, "declared"),
        ["serde (dependencies), serde (dev-dependencies)"]
    );
}

#[test]
fn run_hands_each_package_the_workspace_dependencies_its_manifest_declares() {
    // Arrange
    let workspace = workspace_declaring(vec![ManifestDependency::new(
        "alpha/Cargo.toml",
        "serde",
        "dependencies",
        false,
    )]);

    // Act
    let report = report_of(
        &probe(),
        &workspace,
        &tree(),
        &InMemoryConfigSource::absent(),
        &run_of(&["workspace-dependencies"]),
    );

    // Assert
    assert_eq!(
        described(&report, "workspace-dependencies"),
        ["serde (dependencies)"]
    );
}

#[test]
fn run_lists_each_packages_rules_in_its_roster() {
    // Arrange & Act
    let report = report_of(
        &probe(),
        &workspace(),
        &tree(),
        &InMemoryConfigSource::absent(),
        &run_of(&["plain"]),
    );

    // Assert
    assert_eq!(report.rosters.len(), 1);
    assert_eq!(report.rosters[0].package(), "alpha");
    assert_eq!(report.rosters[0].applied(), ["plain"]);
}

// Where nothing can enable a rule, the failure says nothing would be checked
// and no more.
#[test]
fn run_of_a_tool_with_every_rule_skipped_and_nothing_to_enable_fails_plainly() {
    // Arrange
    let tool = ProbeTool::new(Vec::new());
    let skipped: Vec<String> = run(
        &tool,
        &workspace(),
        &tree(),
        &InMemoryConfigSource::absent(),
        &InMemoryBaselineStore::new(),
        &Invocation {
            list_rules: true,
            ..run_of(&[])
        },
    )
    .expect("a listing")
    .1
    .lines()
    .map(str::to_string)
    .collect();
    let invocation = Invocation {
        skipped_rules: skipped,
        ..run_of(&[])
    };

    // Act
    let failure = run(
        &tool,
        &workspace(),
        &tree(),
        &InMemoryConfigSource::absent(),
        &InMemoryBaselineStore::new(),
        &invocation,
    )
    .expect_err("no rule left");

    // Assert
    assert_eq!(
        failure.to_string(),
        "no rules are configured, so nothing would be checked"
    );
}

#[test]
fn run_over_a_file_breaking_a_rule_reports_it_and_breaks_the_rule() {
    // Arrange
    let invocation = header_run(&["headed"]);

    // Act
    let (outcome, report) = run(
        &probe(),
        &workspace(),
        &tree(),
        &InMemoryConfigSource::absent(),
        &InMemoryBaselineStore::new(),
        &invocation,
    )
    .expect("a run");

    // Assert
    assert_eq!(outcome, RunOutcome::RulesBroken);
    assert_eq!(
        report,
        "scanned=1 fixed=0 baselined=0 stale=0 applied=1 config=none\nsrc/lib.rs:1 headed\n"
    );
}

#[test]
fn run_over_a_file_keeping_the_rule_is_clean() {
    // Arrange
    let tree = tree().with_file("/repo/alpha/src/lib.rs", "// H\npub fn f() {}\n");

    // Act
    let (outcome, report) = run(
        &probe(),
        &workspace(),
        &tree,
        &InMemoryConfigSource::absent(),
        &InMemoryBaselineStore::new(),
        &header_run(&["headed"]),
    )
    .expect("a run");

    // Assert
    assert_eq!(outcome, RunOutcome::Clean);
    assert_eq!(
        report,
        "scanned=1 fixed=0 baselined=0 stale=0 applied=1 config=none\n"
    );
}

// A record alpha declares can carry a dependency into beta, and a trait alpha
// declares can mark beta's data: the rules are built over every member's
// files, once, and each package's rules are handed all of them.
#[test]
fn run_over_a_member_builds_its_rules_over_every_members_files() {
    // Arrange
    let tree = InMemorySourceTree::new()
        .with_file("/repo/alpha/src/context.rs", "pub struct Context;\n")
        .with_file("/repo/beta/src/door.rs", "pub struct Door;\n");

    // Act
    let report = report_of(
        &probe(),
        &workspace_declaring(Vec::new()),
        &tree,
        &InMemoryConfigSource::absent(),
        &run_of(&["workspace"]),
    );

    // Assert
    assert_eq!(
        described(&report, "workspace"),
        [
            "alpha/src/context.rs, beta/src/door.rs",
            "alpha/src/context.rs, beta/src/door.rs"
        ]
    );
}

// A constant beta reads is read all the same when the run walks alpha alone:
// a run scoped to one package still builds its rules over every member.
#[test]
fn run_scoped_to_one_package_builds_its_rules_over_every_member() {
    // Arrange
    let tree = InMemorySourceTree::new()
        .with_file("/repo/alpha/src/limits.rs", "pub const LIMIT: u8 = 1;\n")
        .with_file("/repo/beta/src/b.rs", "fn b() -> u8 {\n    LIMIT\n}\n");
    let invocation = Invocation {
        packages: vec![String::from("alpha")],
        ..run_of(&["workspace"])
    };

    // Act
    let report = report_of(
        &probe(),
        &workspace_declaring(Vec::new()),
        &tree,
        &InMemoryConfigSource::absent(),
        &invocation,
    );

    // Assert
    assert_eq!(
        described(&report, "workspace"),
        ["alpha/src/limits.rs, beta/src/b.rs"]
    );
}

#[test]
fn run_states_a_rule_a_package_section_skips_as_not_applied() {
    // Arrange
    let config = InMemoryConfigSource::holding(ConfigFile::new(
        None,
        None,
        PackageConfig::default(),
        BTreeMap::from([(
            String::from("alpha"),
            PackageConfig::default().with_skip(vec![String::from("other")]),
        )]),
    ));

    // Act
    let report = report_of(
        &probe(),
        &workspace(),
        &tree(),
        &config,
        &run_of(&["plain", "other"]),
    );

    // Assert
    assert_eq!(report.applied, vec![String::from("plain")]);
    assert!(report.skipped.contains(&String::from("other")));
}

#[test]
fn run_sums_an_exclusions_counts_over_every_package() {
    // Arrange
    let tree = InMemorySourceTree::new()
        .with_file("/repo/alpha/src/generated/x.rs", "pub fn x() {}\n")
        .with_file("/repo/beta/src/generated/y.rs", "pub fn y() {}\n");
    let invocation = Invocation {
        excludes: vec![String::from("**/generated/**")],
        ..run_of(&["plain"])
    };

    // Act
    let report = report_of(
        &probe(),
        &workspace_declaring(Vec::new()),
        &tree,
        &InMemoryConfigSource::absent(),
        &invocation,
    );

    // Assert
    assert_eq!(
        report.exclusions,
        vec![(String::from("**/generated/**"), 2)]
    );
}

// A package section's rules stand in for the root's; a section that states
// none takes the root's.
#[test]
fn run_takes_a_sections_rules_over_the_roots_and_the_roots_where_it_states_none() {
    // Arrange
    let config = InMemoryConfigSource::holding(ConfigFile::new(
        None,
        None,
        PackageConfig::new(
            None,
            None,
            None,
            vec![String::from("other")],
            None,
            Vec::new(),
        ),
        BTreeMap::from([
            (
                String::from("alpha"),
                PackageConfig::new(
                    None,
                    None,
                    None,
                    vec![String::from("plain")],
                    None,
                    Vec::new(),
                ),
            ),
            (
                String::from("beta"),
                PackageConfig::new(
                    None,
                    None,
                    None,
                    Vec::new(),
                    None,
                    vec![String::from("**/none/**")],
                ),
            ),
        ]),
    ));
    let invocation = Invocation {
        manifest_directory: path_of("/repo"),
        ..Invocation::default()
    };

    // Act
    let report = report_of(
        &probe(),
        &workspace_declaring(Vec::new()),
        &tree(),
        &config,
        &invocation,
    );

    // Assert
    let applied: Vec<(&str, &[String])> = report
        .rosters
        .iter()
        .map(|roster| (roster.package(), roster.applied()))
        .collect();
    assert_eq!(
        applied,
        vec![
            ("alpha", &[String::from("plain")][..]),
            ("beta", &[String::from("other")][..]),
        ]
    );
}

#[test]
fn run_takes_the_directory_limits_from_the_config_file() {
    // Arrange
    let config = InMemoryConfigSource::holding(ConfigFile::new(
        None,
        None,
        PackageConfig::new(None, Some(1), Some(2), Vec::new(), None, Vec::new()),
        BTreeMap::new(),
    ));

    // Act
    let report = report_of(
        &probe(),
        &workspace(),
        &tree(),
        &config,
        &run_of(&["limits"]),
    );

    // Assert
    assert_eq!(
        described(&report, "limits"),
        ["files Some(1), subfolders Some(2)"]
    );
}

#[test]
fn run_takes_the_offence_threshold_from_the_config_file() {
    // Arrange
    let config = InMemoryConfigSource::holding(ConfigFile::new(
        None,
        Some(5),
        PackageConfig::default(),
        BTreeMap::new(),
    ));

    // Act
    let report = report_of(
        &probe(),
        &workspace(),
        &tree(),
        &config,
        &run_of(&["plain"]),
    );

    // Assert
    assert_eq!(report.threshold, OffenceThreshold::new(5));
}

// Named as the tool names it, beside the manifest.
#[test]
fn run_with_a_config_file_names_it_in_the_report() {
    // Arrange
    let config = InMemoryConfigSource::holding(ConfigFile::new(
        None,
        None,
        PackageConfig::default().with_header_file(path_of("docs/header.txt")),
        Default::default(),
    ));

    // Act
    let (outcome, report) = run(
        &probe(),
        &workspace(),
        &tree(),
        &config,
        &InMemoryBaselineStore::new(),
        &run_of(&["headed"]),
    )
    .expect("a run");

    // Assert
    assert_eq!(outcome, RunOutcome::RulesBroken);
    assert_eq!(
        report,
        "scanned=1 fixed=0 baselined=0 stale=0 applied=1 config=/repo/probe4rust.toml\n\
         src/lib.rs:1 headed\n"
    );
}

// The failure is the config source's, in its own words; the fake names its
// file as stern4rust's.
#[test]
fn run_with_a_config_that_cannot_be_read_fails_naming_it() {
    // Arrange
    let config = InMemoryConfigSource::unreadable();

    // Act
    let failure = run(
        &probe(),
        &workspace(),
        &tree(),
        &config,
        &InMemoryBaselineStore::new(),
        &header_run(&["headed"]),
    )
    .expect_err("an unreadable config");

    // Assert
    assert_eq!(
        failure.to_string(),
        "/repo/stern4rust.toml could not be read"
    );
}

#[test]
fn run_with_a_header_file_given_to_a_tool_reading_none_fails() {
    // Arrange
    let invocation = header_run(&["plain"]);

    // Act
    let failure = run(
        &ProbeTool::new(Vec::new()),
        &workspace(),
        &tree(),
        &InMemoryConfigSource::absent(),
        &InMemoryBaselineStore::new(),
        &invocation,
    )
    .expect_err("a foreign setting");

    // Assert
    assert_eq!(
        failure.to_string(),
        "the command line sets what probe4rust does not read: `header-file` is stern4rust's; \
         move each to its own tool's configuration"
    );
}

#[test]
fn run_with_a_workspace_that_cannot_be_read_fails() {
    // Arrange
    let workspace = InMemoryWorkspaceReader::failing();

    // Act
    let failure = run(
        &probe(),
        &workspace,
        &tree(),
        &InMemoryConfigSource::absent(),
        &InMemoryBaselineStore::new(),
        &header_run(&["headed"]),
    )
    .expect_err("an unreadable workspace");

    // Assert
    assert!(matches!(failure, RunFailure::Workspace(_)));
    assert_eq!(failure.to_string(), "not held");
}

#[test]
fn run_with_a_written_baseline_forgives_what_it_recorded() {
    // Arrange
    let baselines = InMemoryBaselineStore::new();
    let recording = Invocation {
        write_baseline: true,
        ..header_run(&["headed"])
    };
    let judging = Invocation {
        baseline: Some(path_of("/repo/probe4rust-baseline.json")),
        ..header_run(&["headed"])
    };
    let config = InMemoryConfigSource::absent();

    // Act
    let (recorded, said) = run(
        &probe(),
        &workspace(),
        &tree(),
        &config,
        &baselines,
        &recording,
    )
    .expect("a recording");

    // Assert
    assert_eq!(recorded, RunOutcome::Clean);
    assert_eq!(
        said,
        "probe4rust wrote 1 offence(s) to /repo/probe4rust-baseline.json\n"
    );

    // Act
    let (judged, report) = run(
        &probe(),
        &workspace(),
        &tree(),
        &config,
        &baselines,
        &judging,
    )
    .expect("a judged run");

    // Assert
    assert_eq!(judged, RunOutcome::Clean);
    assert_eq!(
        report,
        "scanned=1 fixed=0 baselined=1 stale=0 applied=1 config=none\n"
    );
}

#[test]
fn run_with_an_exclusion_covering_every_file_scans_nothing() {
    // Arrange
    let invocation = Invocation {
        excludes: vec![String::from("**")],
        ..header_run(&["headed"])
    };

    // Act
    let (outcome, report) = run(
        &probe(),
        &workspace(),
        &tree(),
        &InMemoryConfigSource::absent(),
        &InMemoryBaselineStore::new(),
        &invocation,
    )
    .expect("a run");

    // Assert
    assert_eq!(outcome, RunOutcome::Clean);
    assert_eq!(
        report,
        "scanned=0 fixed=0 baselined=0 stale=0 applied=1 config=none\n"
    );
}

#[test]
fn run_with_an_unknown_package_fails_naming_it() {
    // Arrange
    let invocation = Invocation {
        packages: vec![String::from("gamma")],
        ..header_run(&["headed"])
    };

    // Act
    let failure = run(
        &probe(),
        &workspace(),
        &tree(),
        &InMemoryConfigSource::absent(),
        &InMemoryBaselineStore::new(),
        &invocation,
    )
    .expect_err("an unknown package");

    // Assert
    assert_eq!(
        failure.to_string(),
        "package `gamma` is not in this workspace"
    );
}

#[test]
fn run_with_an_unknown_rule_name_fails_naming_it() {
    // Arrange
    let invocation = header_run(&["no-such-rule"]);

    // Act
    let failure = run(
        &probe(),
        &workspace(),
        &tree(),
        &InMemoryConfigSource::absent(),
        &InMemoryBaselineStore::new(),
        &invocation,
    )
    .expect_err("an unknown rule");

    // Assert
    assert!(
        failure
            .to_string()
            .starts_with("unknown rule name(s): no-such-rule -- the rules are: readable-source,"),
        "{failure}"
    );
}

#[test]
fn run_with_an_unreadable_file_reports_it_against_readable_source() {
    // Arrange
    let tree = tree().with_unreadable_file("/repo/alpha/src/lib.rs");

    // Act
    let (outcome, report) = run(
        &probe(),
        &workspace(),
        &tree,
        &InMemoryConfigSource::absent(),
        &InMemoryBaselineStore::new(),
        &run_of(&["readable-source"]),
    )
    .expect("a run");

    // Assert
    assert_eq!(outcome, RunOutcome::RulesBroken);
    assert_eq!(
        report,
        "scanned=1 fixed=0 baselined=0 stale=0 applied=1 config=none\nsrc/lib.rs:1 readable-source\n"
    );
}

#[test]
fn run_with_an_unreadable_header_file_fails_naming_it() {
    // Arrange
    let tree = InMemorySourceTree::new().with_file("/repo/alpha/src/lib.rs", "pub fn f() {}\n");

    // Act
    let failure = run(
        &probe(),
        &workspace(),
        &tree,
        &InMemoryConfigSource::absent(),
        &InMemoryBaselineStore::new(),
        &header_run(&["headed"]),
    )
    .expect_err("no header file");

    // Assert
    assert_eq!(
        failure.to_string(),
        "failed to read header file /repo/docs/header.txt"
    );
}

// A setting another tool reads, in this tool's file, is refused before the run
// reads anything by it.
#[test]
fn run_with_another_tools_setting_in_its_config_file_fails_naming_both() {
    // Arrange
    let config = InMemoryConfigSource::holding(
        ConfigFile::new(None, None, PackageConfig::default(), BTreeMap::new())
            .with_data_traits(vec![String::from("Numeric")]),
    );

    // Act
    let failure = run(
        &ProbeTool::new(vec![Setting::HeaderFile]),
        &workspace(),
        &tree(),
        &config,
        &InMemoryBaselineStore::new(),
        &run_of(&["plain"]),
    )
    .expect_err("a foreign setting");

    // Assert
    assert_eq!(
        failure.to_string(),
        "/repo/probe4rust.toml sets what probe4rust does not read: `data-traits` is \
         grout4rust's; move each to its own tool's configuration"
    );
}

// The configuration's data traits reach the tool's rule set, which works the
// workspace's analyses out with them.
#[test]
fn run_with_data_traits_in_the_configuration_hands_them_to_the_rule_set() {
    // Arrange
    let config = InMemoryConfigSource::holding(
        ConfigFile::new(None, None, PackageConfig::default(), BTreeMap::new())
            .with_data_traits(vec![String::from("Numeric"), String::from("Widget")]),
    );

    // Act
    let report = report_of(
        &probe(),
        &workspace(),
        &tree(),
        &config,
        &run_of(&["data-traits"]),
    );

    // Assert
    assert_eq!(described(&report, "data-traits"), ["Numeric, Widget"]);
    assert_eq!(broken(&report), ["data-traits"]);
}

#[test]
fn run_with_every_rule_skipped_fails_for_want_of_a_rule() {
    // Arrange
    let skipped: Vec<String> = run(
        &probe(),
        &workspace(),
        &tree(),
        &InMemoryConfigSource::absent(),
        &InMemoryBaselineStore::new(),
        &Invocation {
            list_rules: true,
            ..run_of(&[])
        },
    )
    .expect("a listing")
    .1
    .lines()
    .map(str::to_string)
    .collect();
    let invocation = Invocation {
        skipped_rules: skipped,
        ..run_of(&[])
    };

    // Act
    let failure = run(
        &probe(),
        &workspace(),
        &tree(),
        &InMemoryConfigSource::absent(),
        &InMemoryBaselineStore::new(),
        &invocation,
    )
    .expect_err("no rule left");

    // Assert
    assert!(matches!(failure, RunFailure::NoRules(_)));
    assert_eq!(
        failure.to_string(),
        "no rules are configured, so nothing would be checked -- pass --header-file to enable \
         the header rule"
    );
}

#[test]
fn run_with_fix_writes_the_repaired_file_back_and_counts_it() {
    // Arrange
    let tree = tree().with_file("/repo/alpha/tests/a_tests.rs", "MISORDERED\n");
    let invocation = Invocation {
        fix: true,
        ..run_of(&["ordering"])
    };

    // Act
    let (outcome, report) = run(
        &probe(),
        &workspace(),
        &tree,
        &InMemoryConfigSource::absent(),
        &InMemoryBaselineStore::new(),
        &invocation,
    )
    .expect("a run");

    // Assert
    assert_eq!(outcome, RunOutcome::Clean);
    assert_eq!(
        report,
        "scanned=2 fixed=1 baselined=0 stale=0 applied=1 config=none\n"
    );
    assert_eq!(tree.written(), [path_of("/repo/alpha/tests/a_tests.rs")]);
    assert_eq!(
        tree.contents_of("/repo/alpha/tests/a_tests.rs"),
        Some(String::from("ORDERED\n"))
    );
}

#[test]
fn run_with_rules_lists_every_rule_the_registry_holds() {
    // Arrange
    let invocation = Invocation {
        list_rules: true,
        ..run_of(&[])
    };

    // Act
    let (outcome, listing) = run(
        &probe(),
        &InMemoryWorkspaceReader::failing(),
        &InMemorySourceTree::new(),
        &InMemoryConfigSource::unreadable(),
        &InMemoryBaselineStore::new(),
        &invocation,
    )
    .expect("a listing");

    // Assert
    assert_eq!(outcome, RunOutcome::Clean);
    assert_eq!(listing.lines().count(), 12);
    assert!(listing.starts_with("readable-source\n"), "{listing}");
    assert!(listing.ends_with("headed\n"), "{listing}");
}

#[test]
fn run_with_the_header_rule_selected_but_no_header_file_fails() {
    // Arrange
    let invocation = run_of(&["headed"]);

    // Act
    let failure = run(
        &probe(),
        &workspace(),
        &tree(),
        &InMemoryConfigSource::absent(),
        &InMemoryBaselineStore::new(),
        &invocation,
    )
    .expect_err("no header");

    // Assert
    assert_eq!(
        failure.to_string(),
        "--rule headed needs --header-file, otherwise the run would apply no rules at all"
    );
}
