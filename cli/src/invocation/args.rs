// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use std::path::Path;
use std::path::PathBuf;

use clap::CommandFactory;
use clap::FromArgMatches;
use clap::Parser;
use stern4rust::settings::invocation::Invocation;
use stern4rust::source::source_path::SourcePath;

use crate::invocation::output_format::OutputFormat;
use crate::invocation::unusable_path::UnusablePath;
use crate::system::portable_path::PortablePath;

// The command's name and version are the tool's, given when the arguments are
// parsed: every tool on the engine takes the same arguments.
#[derive(Clone, Debug, Parser)]
#[command(about = "Check Rust packages and fail the build when the rule is broken")]
pub struct Args {
    /// Workspace or package manifest to analyse. Defaults to the Cargo.toml in
    /// the current directory, which is what makes a bare `cargo stern4rust`
    /// work from inside the thing being judged.
    #[arg(long)]
    manifest_path: Option<PathBuf>,

    /// Restrict the run to these packages; repeatable. Omit to take the
    /// manifest's own package, or every member if it is a workspace root.
    /// Naming a package that the manifest does not scan is an error rather than
    /// an empty run, because a typo in a gate script otherwise reads as a pass.
    #[arg(long = "package")]
    packages: Vec<String>,

    /// File holding the header every .rs file must open with. It is data rather
    /// than a built-in constant because it is never the same twice: MIT here,
    /// Apache 2.0 in a sibling repository, and a different year again next year.
    #[arg(long)]
    header_file: Option<PathBuf>,

    /// How to report. The table is for a person; `json` is the same run as a
    /// document, for a gate script or an agent that would otherwise have to
    /// guess where one column of the table ends and the next begins.
    #[arg(long, value_enum, default_value_t = OutputFormat::Text)]
    format: OutputFormat,

    /// How many offences the report prints. A first run against a large
    /// codebase can find a thousand, and a thousand rows is a wall rather than
    /// a report. The cap is on what is shown and never on what is counted:
    /// the summary, the omitted count and the exit code all see every offence.
    /// Use 0 for no limit.
    /// Option rather than a defaulted value so that "not passed" is
    /// distinguishable from "passed the default": without that, a
    /// stern4rust.toml could never set the threshold, because every run would
    /// look like the reader had asked for 100 on the command line.
    #[arg(long)]
    offence_threshold: Option<usize>,

    /// List every rule with a line saying what it wants, a scrap of source
    /// that breaks it and the same scrap put right, then exit without
    /// scanning. Answers the question a first run raises -- what does this
    /// rule actually want -- without needing a codebase to ask it against.
    #[arg(long = "rules")]
    list_rules: bool,

    /// Apply only these rules; repeatable. Omit to apply every rule. Naming one
    /// makes the selection a whitelist, which is what lets a codebase facing
    /// hundreds of offences gate on one rule today and the rest as it goes.
    #[arg(long = "rule")]
    rules: Vec<String>,

    /// Repair what can be repaired mechanically, then report what is left.
    /// Only test-file-structure offences are fixable today: item order, section
    /// order and blank lines. Everything else is reported unchanged, and the
    /// report says how many offences were fixed and how many were not.
    #[arg(long)]
    fix: bool,

    /// Offences recorded here are not reported and do not fail the run. What
    /// lets a codebase with hundreds of existing offences enforce every rule
    /// against new code without first fixing the old. The count of suppressed
    /// offences is always in the summary, never hidden.
    #[arg(long)]
    baseline: Option<PathBuf>,

    /// Record the current offences as the baseline and exit clean, instead of
    /// judging against one. Writes to --baseline, or to stern4rust-baseline.json
    /// beside the manifest.
    #[arg(long)]
    write_baseline: bool,

    /// Keep these paths out of the run; repeatable, matched as a glob against
    /// the package-relative path. For a tree the repository cannot move --
    /// vendored source, generated output. Every pattern is named in the report
    /// with how many files it removed, including zero, so an exclusion is
    /// something the reader can see rather than a silence.
    #[arg(long = "exclude")]
    excludes: Vec<String>,

    /// Do not apply these rules; repeatable. Subtracted from whatever --rule
    /// selected, so skipping wins over selecting.
    #[arg(long = "skip")]
    skipped_rules: Vec<String>,
}

impl Args {
    // As `cargo <tool>`, with clap's usage, help, version and errors all naming
    // it, exactly as a derived name would; a malformed command line exits the
    // way clap always exits it.
    pub fn parse_for<I>(tool: &str, version: &str, argv: I) -> Self
    where
        I: IntoIterator<Item = String>,
    {
        let mut command = Self::command()
            .name(format!("cargo-{tool}"))
            .bin_name(format!("cargo {tool}"))
            .version(version.to_string());
        let mut matches = command
            .clone()
            .get_matches_from(Self::without_cargo_subcommand(tool, argv));
        Self::from_arg_matches_mut(&mut matches)
            .unwrap_or_else(|error| error.format(&mut command).exit())
    }

    pub fn baseline(&self) -> Option<&Path> {
        self.baseline.as_deref()
    }

    pub fn excludes(&self) -> &[String] {
        &self.excludes
    }

    pub fn fix(&self) -> bool {
        self.fix
    }

    pub fn format(&self) -> OutputFormat {
        self.format
    }

    pub fn header_file(&self) -> Option<&Path> {
        self.header_file.as_deref()
    }

    // What the core is asked, with every path in its terms. The config file and
    // a default baseline live beside the manifest, so the manifest's directory
    // goes in; the manifest itself stays here, for cargo.
    pub fn invocation(&self, tool: &str) -> Result<Invocation, UnusablePath> {
        Ok(Invocation {
            baseline: Self::portable(tool, "--baseline", self.baseline())?,
            excludes: self.excludes.clone(),
            fix: self.fix,
            header_file: Self::portable(tool, "--header-file", self.header_file())?,
            list_rules: self.list_rules,
            manifest_directory: Self::portable(
                tool,
                "--manifest-path",
                Some(&self.manifest_directory()),
            )?
            .unwrap_or_default(),
            offence_threshold: self.offence_threshold,
            packages: self.packages.clone(),
            rules: self.rules.clone(),
            skipped_rules: self.skipped_rules.clone(),
            write_baseline: self.write_baseline,
        })
    }

    pub fn list_rules(&self) -> bool {
        self.list_rules
    }

    pub fn manifest_path(&self) -> Option<&Path> {
        self.manifest_path.as_deref()
    }

    pub fn offence_threshold(&self) -> Option<usize> {
        self.offence_threshold
    }

    pub fn packages(&self) -> &[String] {
        &self.packages
    }

    pub fn rules(&self) -> &[String] {
        &self.rules
    }

    pub fn skipped_rules(&self) -> &[String] {
        &self.skipped_rules
    }

    /// Cargo invokes `cargo stern4rust` as `cargo-stern4rust stern4rust ...`, so
    /// the subcommand name arrives as an extra leading argument that clap would
    /// otherwise reject. Running the binary directly does not repeat it, which
    /// is why the strip is conditional rather than unconditional.
    pub fn without_cargo_subcommand<I>(tool: &str, args: I) -> Vec<String>
    where
        I: IntoIterator<Item = String>,
    {
        let args: Vec<String> = args.into_iter().collect();
        if args.get(1).map(String::as_str) != Some(tool) {
            return args;
        }
        let mut forwarded = Vec::with_capacity(args.len() - 1);
        forwarded.extend(args.iter().take(1).cloned());
        forwarded.extend(args.into_iter().skip(2));
        forwarded
    }

    pub fn write_baseline(&self) -> bool {
        self.write_baseline
    }

    // The config lives beside the manifest it configures, so a workspace and a
    // package in it can hold different ones.
    fn manifest_directory(&self) -> PathBuf {
        self.manifest_path()
            .and_then(|path| path.parent())
            .map(Path::to_path_buf)
            .unwrap_or_else(|| PathBuf::from("."))
    }

    fn portable(
        tool: &str,
        flag: &str,
        path: Option<&Path>,
    ) -> Result<Option<SourcePath>, UnusablePath> {
        path.map(|path| {
            PortablePath::of(path).ok_or_else(|| UnusablePath {
                flag: flag.to_string(),
                shown: path.to_string_lossy().into_owned(),
                tool: tool.to_string(),
            })
        })
        .transpose()
    }
}
