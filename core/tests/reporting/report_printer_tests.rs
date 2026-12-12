// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

// Rendering the report a person reads.
//
// render returns the document instead of writing it, which is what lets these
// assert on what comes out rather than only that nothing panicked -- including
// the shapes the writing path used to be pinned against only for not panicking:
// no offences, one, many, and a path far wider than its column heading. Writing
// it out is the command line's.

use stern4rust::reporting::offence::Offence;
use stern4rust::reporting::offence_threshold::OffenceThreshold;
use stern4rust::reporting::package_roster::PackageRoster;
use stern4rust::reporting::report_printer::ReportPrinter;
use stern4rust::reporting::unconfigured_rule::UnconfiguredRule;

fn many(count: usize) -> Vec<Offence> {
    (1..=count)
        .map(|line| offence("src/a.rs", line, "header"))
        .collect()
}

fn offence(file: &str, line: usize, rule: &'static str) -> Offence {
    Offence::new(
        file,
        line,
        rule,
        "something is wrong".to_string(),
        "do the thing that makes it right".to_string(),
    )
}

// The case a bare total would hide: a pattern naming a tree that has moved or
// been deleted goes on looking like it is doing work.
#[test]
fn render_names_a_pattern_that_matched_nothing_as_such() {
    // Arrange
    let printer = ReportPrinter::new("stern4rust", 4)
        .with_exclusions(vec![("gone/**".to_string(), 0), ("live/**".to_string(), 3)]);

    // Act
    let report = printer.render(&[]);

    // Assert
    assert!(report.contains("matched nothing: gone/**"), "{report}");
    assert!(!report.contains("matched nothing: live/**"), "{report}");
}

// A count answers "how many", which is only useful to a reader who already
// knows how many there are. The names answer what was actually checked.
// An exclusion is only acceptable if the reader can see it. A tree removed
// from the report with no number beside it is the silent skip the walker had
// until 0.4.0.
#[test]
fn render_names_each_exclusion_with_the_files_it_removed() {
    // Arrange
    let printer =
        ReportPrinter::new("stern4rust", 4).with_exclusions(vec![("fixture/**".to_string(), 27)]);

    // Act
    let report = printer.render(&[]);

    // Assert
    assert!(
        report.contains("excluded: fixture/** (27 files)"),
        "{report}"
    );
    assert!(report.contains("files_excluded=27"), "{report}");
}

#[test]
fn render_names_the_rules_that_were_applied() {
    // Arrange & Act
    let report = ReportPrinter::new("stern4rust", 1)
        .with_rules(
            vec!["header".to_string(), "tests-layout".to_string()],
            Vec::new(),
            Vec::new(),
        )
        .render(&[]);

    // Assert
    assert!(
        report.contains("applied: header, tests-layout"),
        "got {report}"
    );
}

// A run with rules switched off must never read as a run that checked
// everything. This is the same refusal as the omitted-offence note, one level
// up: what was not looked at is part of the finding.
#[test]
fn render_names_the_rules_that_were_not_applied() {
    // Arrange & Act
    let report = ReportPrinter::new("stern4rust", 1)
        .with_rules(
            vec!["header".to_string()],
            vec!["tests-layout".to_string(), "test-free-source".to_string()],
            Vec::new(),
        )
        .render(&[offence("src/a.rs", 1, "header")]);

    // Assert
    assert!(
        report.contains("not applied: tests-layout (skipped), test-free-source (skipped)"),
        "got {report}"
    );
    assert!(
        report.contains("rules_applied=1 rules_skipped=2"),
        "got {report}"
    );
}

// The reason a rule is missing travels with it, per package, or a reader with a
// workspace has no idea which member to go and fix.
#[test]
fn render_of_a_package_whose_rule_could_not_run_names_the_requirement() {
    // Arrange
    let printer = ReportPrinter::new("stern4rust", 9).with_package_rosters(vec![
        PackageRoster::new("node", vec!["header".to_string()], Vec::new(), Vec::new()),
        PackageRoster::new(
            "fixture",
            vec!["header".to_string()],
            Vec::new(),
            vec![UnconfiguredRule {
                name: "spdx-matches-manifest",
                requirement: "needs a `license` field in Cargo.toml",
            }],
        ),
    ]);

    // Act
    let report = printer.render(&[]);

    // Assert
    assert!(report.contains("spdx-matches-manifest (needs a `license` field in Cargo.toml)"));
    assert!(report.contains("fixture:"));
}

// One package is not a workspace, and naming it would be noise.
#[test]
fn render_of_a_single_package_states_one_roster_without_naming_it() {
    // Arrange
    let printer =
        ReportPrinter::new("stern4rust", 9).with_package_rosters(vec![PackageRoster::new(
            "cargo-stern4rust",
            vec!["header".to_string()],
            Vec::new(),
            Vec::new(),
        )]);

    // Act
    let report = printer.render(&[]);

    // Assert
    assert!(report.contains("applied: header"));
    assert!(!report.contains("cargo-stern4rust:"));
}

// Loudly, and naming the flag that raises it. A cap nobody was told about
// reads as "that was all of them".
#[test]
fn render_of_more_offences_than_the_threshold_says_how_many_are_not_shown() {
    // Arrange & Act
    let report = ReportPrinter::new("stern4rust", 1)
        .with_threshold(OffenceThreshold::new(3))
        .render(&many(10));

    // Assert
    assert!(report.contains("7 more"), "got {report}");
    assert!(report.contains("--offence-threshold"), "got {report}");
}

#[test]
fn render_of_more_offences_than_the_threshold_shows_only_the_threshold() {
    // Arrange & Act
    let report = ReportPrinter::new("stern4rust", 1)
        .with_threshold(OffenceThreshold::new(3))
        .render(&many(10));

    // Assert
    assert_eq!(report.matches("something is wrong").count(), 3);
}

#[test]
fn render_of_no_offences_says_every_rule_is_satisfied() {
    // Arrange & Act
    let report = ReportPrinter::new("stern4rust", 9).render(&[]);

    // Assert
    assert!(report.contains("All rules are satisfied."));
    assert!(report.contains(
        "files_scanned=9 files_excluded=0 offences=0 baselined=0 fixed=0 rules_broken=0"
    ));
}

// "All rules are satisfied" is only true when all of them ran.
#[test]
fn render_of_no_offences_with_a_skipped_rule_says_applied_rules_are_satisfied() {
    // Arrange & Act
    let report = ReportPrinter::new("stern4rust", 9)
        .with_rules(
            vec!["header".to_string()],
            vec!["tests-layout".to_string()],
            Vec::new(),
        )
        .render(&[]);

    // Assert
    assert!(
        report.contains("All applied rules are satisfied."),
        "got {report}"
    );
    assert!(!report.contains("All rules are satisfied."), "got {report}");
    assert!(report.contains("not applied: tests-layout"), "got {report}");
}

// A workspace whose members all answer to the same rules reads exactly as one
// package does. This is the case that must not change: every repository in this
// family is one rule set, every gate script parses what it prints, and a report
// that grew a block per package for no reason would be worse than the one it
// replaced.
#[test]
fn render_of_packages_that_agree_states_one_roster() {
    // Arrange
    let printer = ReportPrinter::new("stern4rust", 9).with_package_rosters(vec![
        PackageRoster::new(
            "node",
            vec!["header".to_string(), "test-naming".to_string()],
            Vec::new(),
            Vec::new(),
        ),
        PackageRoster::new(
            "node-infra",
            vec!["header".to_string(), "test-naming".to_string()],
            Vec::new(),
            Vec::new(),
        ),
    ]);

    // Act
    let report = printer.render(&[]);

    // Assert
    assert!(report.contains("applied: header, test-naming"));
    assert!(!report.contains("node"));
    assert_eq!(report.matches("applied:").count(), 1);
}

// And the case the block exists for. `applied: header, test-naming` would be
// false for validation, which applies one of them.
#[test]
fn render_of_packages_that_differ_states_a_roster_each() {
    // Arrange
    let printer = ReportPrinter::new("stern4rust", 9).with_package_rosters(vec![
        PackageRoster::new(
            "node",
            vec!["header".to_string(), "test-naming".to_string()],
            Vec::new(),
            Vec::new(),
        ),
        PackageRoster::new(
            "validation",
            vec!["header".to_string()],
            vec!["test-naming".to_string()],
            Vec::new(),
        ),
    ]);

    // Act
    let report = printer.render(&[]);

    // Assert
    assert!(report.contains("node:"));
    assert!(report.contains("validation:"));
    assert!(report.contains("not applied: test-naming (skipped)"));
}

// Every offence carries what to do about it, so every row is followed by one.
#[test]
fn render_puts_a_correction_under_every_offence() {
    // Arrange
    let offences = [
        offence("src/a.rs", 1, "header"),
        offence("src/b.rs", 2, "header"),
    ];

    // Act
    let report = ReportPrinter::new("stern4rust", 2).render(&offences);

    // Assert
    assert_eq!(
        report
            .matches("fix: do the thing that makes it right")
            .count(),
        2
    );
}

// Beneath the row it belongs to, indented past the columns, so the table stays
// scannable and the correction is unambiguously attached to one offence.
#[test]
fn render_puts_the_correction_on_its_own_line_after_the_offence() {
    // Arrange & Act
    let report = ReportPrinter::new("stern4rust", 1).render(&[offence("src/a.rs", 1, "header")]);
    let lines: Vec<&str> = report.lines().collect();

    // Assert
    let row = lines
        .iter()
        .position(|line| line.contains("something is wrong"))
        .expect("the offence row");
    assert!(lines[row + 1].trim_start().starts_with("fix: "));
    assert!(
        lines[row + 1].starts_with("    "),
        "got {:?}",
        lines[row + 1]
    );
}

// Skipped and unconfigured are both "did not run" and are not the same thing.
// One is a choice the reader made; the other is a flag they did not pass, and
// saying which is the difference between a note and an instruction.
#[test]
fn render_says_why_each_rule_was_not_applied() {
    // Arrange & Act
    let report = ReportPrinter::new("stern4rust", 1)
        .with_rules(
            vec!["readable-source".to_string()],
            vec!["tests-layout".to_string()],
            vec![("header".to_string(), "needs --header-file".to_string())],
        )
        .render(&[]);

    // Assert
    assert!(report.contains("tests-layout (skipped)"), "got {report}");
    // The rule says what it needs, so the line carries a correction rather than
    // only a verdict. A bare "(not configured)" told the reader nothing to do.
    assert!(
        report.contains("header (needs --header-file)"),
        "got {report}"
    );
    assert!(
        report.contains("rules_applied=1 rules_skipped=1 rules_unconfigured=1"),
        "got {report}"
    );
}

#[test]
fn render_shows_the_file_line_and_rule_of_every_offence() {
    // Arrange & Act
    let report = ReportPrinter::new("stern4rust", 2).render(&[
        offence("src/a.rs", 1, "header"),
        offence("tests/b_tests.rs", 42, "test-file-structure"),
    ]);

    // Assert
    assert!(report.contains("src/a.rs"));
    assert!(report.contains("tests/b_tests.rs"));
    assert!(report.contains("42"));
    assert!(report.contains("test-file-structure"));
}

#[test]
fn render_summarises_two_offences_of_one_rule_as_one_broken_rule() {
    // Arrange & Act
    let report = ReportPrinter::new("stern4rust", 5).render(&[
        offence("src/a.rs", 1, "header"),
        offence("src/b.rs", 2, "header"),
    ]);

    // Assert
    assert!(report.contains(
        "files_scanned=5 files_excluded=0 offences=2 baselined=0 fixed=0 rules_broken=1"
    ));
}

// The cap is on what is shown, never on what is counted. A summary that said
// 3 when the tree holds 10 would be this tool doing the exact thing it exists
// to catch.
#[test]
fn render_summary_counts_every_offence_even_when_some_are_not_shown() {
    // Arrange & Act
    let report = ReportPrinter::new("stern4rust", 1)
        .with_threshold(OffenceThreshold::new(3))
        .render(&many(10));

    // Assert
    assert!(
        report.contains(
            "files_scanned=1 files_excluded=0 offences=10 baselined=0 fixed=0 rules_broken=1"
        ),
        "got {report}"
    );
}

#[test]
fn render_with_a_baseline_every_entry_of_which_matched_states_no_stale_entries() {
    // Arrange & Act
    let report = ReportPrinter::new("stern4rust", 1)
        .with_baseline(Some(String::from("stern4rust-baseline.json")), 2, 0)
        .render(&[]);

    // Assert
    assert!(report.contains("(2 suppressed)"), "got {report}");
    assert!(!report.contains("matched nothing"), "got {report}");
}

// Columns are sized to their contents, so a path longer than the heading must
// widen the column rather than overflow it.
#[test]
fn render_with_a_path_far_wider_than_its_heading_widens_its_column() {
    // Arrange
    let printer = ReportPrinter::new("stern4rust", 1);
    let long = "crates/deeply/nested/package/src/module/submodule/subject.rs";

    // Act
    let report = printer.render(&[offence(long, 1234, "header")]);

    // Assert
    assert_eq!(
        report,
        "stern4rust report\n\
         \n\
         file                                                          line  rule    offence\n\
         ------------------------------------------------------------  ----  ------  ------------------\n\
         crates/deeply/nested/package/src/module/submodule/subject.rs  1234  header  something is wrong\n\
         \x20                                                                           fix: do the thing that makes it right\n\
         \n\
         summary: files_scanned=1 files_excluded=0 offences=1 baselined=0 fixed=0 rules_broken=1 rules_applied=0 rules_skipped=0 rules_unconfigured=0"
    );
}

// Gate scripts across this family parse the summary with a regex. Whatever the
// roster does above it, the line they read keeps its shape.
#[test]
fn render_with_differing_rosters_keeps_the_summary_line_intact() {
    // Arrange
    let printer = ReportPrinter::new("stern4rust", 9).with_package_rosters(vec![
        PackageRoster::new("node", vec!["header".to_string()], Vec::new(), Vec::new()),
        PackageRoster::new(
            "validation",
            Vec::new(),
            vec!["header".to_string()],
            Vec::new(),
        ),
    ]);

    // Act
    let report = printer.render(&[]);

    // Assert
    assert!(report.contains("summary: files_scanned=9"));
    assert_eq!(report.matches("summary:").count(), 1);
}

#[test]
fn render_with_no_offences_says_every_rule_is_satisfied() {
    // Arrange
    let printer = ReportPrinter::new("stern4rust", 0);

    // Act
    let report = printer.render(&[]);

    // Assert
    assert_eq!(
        report,
        "stern4rust report\n\
         \n\
         All rules are satisfied.\n\
         \n\
         summary: files_scanned=0 files_excluded=0 offences=0 baselined=0 fixed=0 rules_broken=0 rules_applied=0 rules_skipped=0 rules_unconfigured=0"
    );
}

#[test]
fn render_with_offences_from_several_rules_lists_each_with_its_fix() {
    // Arrange
    let printer = ReportPrinter::new("stern4rust", 3);

    // Act
    let report = printer.render(&[
        offence("src/a.rs", 1, "header"),
        offence("tests/b_tests.rs", 42, "test-file-structure"),
        offence("src/c.rs", 7, "header"),
    ]);

    // Assert
    assert_eq!(
        report,
        "stern4rust report\n\
         \n\
         file              line  rule                 offence\n\
         ----------------  ----  -------------------  ------------------\n\
         src/a.rs             1  header               something is wrong\n\
         \x20                                            fix: do the thing that makes it right\n\
         tests/b_tests.rs    42  test-file-structure  something is wrong\n\
         \x20                                            fix: do the thing that makes it right\n\
         src/c.rs             7  header               something is wrong\n\
         \x20                                            fix: do the thing that makes it right\n\
         \n\
         summary: files_scanned=3 files_excluded=0 offences=3 baselined=0 fixed=0 rules_broken=2 rules_applied=0 rules_skipped=0 rules_unconfigured=0"
    );
}

#[test]
fn render_with_one_offence_lists_it_with_its_fix() {
    // Arrange
    let printer = ReportPrinter::new("stern4rust", 1);

    // Act
    let report = printer.render(&[offence("src/a.rs", 1, "header")]);

    // Assert
    assert_eq!(
        report,
        "stern4rust report\n\
         \n\
         file      line  rule    offence\n\
         --------  ----  ------  ------------------\n\
         src/a.rs     1  header  something is wrong\n\
         \x20                       fix: do the thing that makes it right\n\
         \n\
         summary: files_scanned=1 files_excluded=0 offences=1 baselined=0 fixed=0 rules_broken=1 rules_applied=0 rules_skipped=0 rules_unconfigured=0"
    );
}

#[test]
fn with_baseline_puts_the_suppressed_count_in_the_report() {
    // Arrange
    let printer =
        ReportPrinter::new("stern4rust", 1).with_baseline(Some("bl.json".to_string()), 7, 2);

    // Act
    let report = printer.render(&[]);

    // Assert
    assert!(
        report.contains("baseline: bl.json (7 suppressed)"),
        "{report}"
    );
    assert!(
        report.contains("2 baseline entries matched nothing"),
        "{report}"
    );
    assert!(report.contains("baselined=7"), "{report}");
}

#[test]
fn with_config_file_names_the_config_the_run_used() {
    // Arrange
    let printer =
        ReportPrinter::new("stern4rust", 1).with_config_file(Some("stern4rust.toml".to_string()));

    // Act
    let report = printer.render(&[]);

    // Assert
    assert!(report.contains("config: stern4rust.toml"), "{report}");
}

#[test]
fn with_fixed_reports_how_many_files_were_rewritten() {
    // Arrange
    let printer = ReportPrinter::new("stern4rust", 1).with_fixed(12);

    // Act
    let report = printer.render(&[]);

    // Assert
    assert!(report.contains("fixed: 12 file(s) rewritten"), "{report}");
    assert!(report.contains("fixed=12"), "{report}");
}
