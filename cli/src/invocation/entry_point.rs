// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use std::path::Path;

use anyhow::Result;
use stern4rust::reporting::run_outcome::RunOutcome;
use stern4rust::reporting::text_report_renderer::TextReportRenderer;
use stern4rust::runner::Runner;
use stern4rust::traits::report_renderer::ReportRenderer;
use stern4rust::traits::tool::Tool;

use crate::invocation::args::Args;
use crate::invocation::output_format::OutputFormat;
use crate::reporting::json_report_renderer::JsonReportRenderer;
use crate::system::cargo_workspace_reader::CargoWorkspaceReader;
use crate::system::json_baseline_store::JsonBaselineStore;
use crate::system::toml_config_source::TomlConfigSource;
use crate::system::walkdir_source_tree::WalkdirSourceTree;

// The composition root: the command line in, the report out on stdout, a
// verdict back. The one place cargo metadata, the real file system, TOML, JSON
// and stdout are chosen; everything it composes is the core's, tested without
// them. The tool is the one thing it is given: which command it is, and what
// that command judges with.
pub struct EntryPoint<'a> {
    tool: &'a dyn Tool,
}

impl<'a> EntryPoint<'a> {
    pub fn new(tool: &'a dyn Tool) -> Self {
        Self { tool }
    }

    // The verdict as the process's exit code: 0 clean, 2 a rule broken, and 1
    // for a run that could not judge anything, whose reason goes to stderr
    // under the tool's name. Collapsing the last two would make "I could not
    // read your code" indistinguishable from "your code is fine".
    pub fn exit_code<I>(&self, argv: I) -> i32
    where
        I: IntoIterator<Item = String>,
    {
        match self.run(argv) {
            Ok(outcome) => outcome.exit_code(),
            Err(error) => {
                eprintln!("{}: {error:#}", self.tool.name());
                1
            }
        }
    }

    pub fn run<I>(&self, argv: I) -> Result<RunOutcome>
    where
        I: IntoIterator<Item = String>,
    {
        let (outcome, report) = self.run_reporting(argv)?;
        println!("{report}");
        Ok(outcome)
    }

    // The same run, handing back what it would have printed, so a test can
    // assert on what was said as well as on the verdict.
    pub fn run_reporting<I>(&self, argv: I) -> Result<(RunOutcome, String)>
    where
        I: IntoIterator<Item = String>,
    {
        let name = self.tool.name();
        let args = Args::parse_for(name, self.tool.version(), argv);
        let invocation = args.invocation(name)?;
        let workspace_reader =
            CargoWorkspaceReader::new(args.manifest_path().map(Path::to_path_buf));
        let source_tree = WalkdirSourceTree::new();
        let config_source = TomlConfigSource::new(name, self.tool.config_file());
        let baseline_store = JsonBaselineStore::new();
        let text = TextReportRenderer::new(name);
        let json = JsonReportRenderer::new();
        let renderer: &dyn ReportRenderer = match args.format() {
            OutputFormat::Text => &text,
            OutputFormat::Json => &json,
        };
        Ok(Runner::new(
            &workspace_reader,
            &source_tree,
            &config_source,
            &baseline_store,
            renderer,
            self.tool,
        )
        .run(&invocation)?)
    }
}
