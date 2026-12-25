// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use alloc::string::String;
use alloc::string::ToString;
use alloc::vec::Vec;

use crate::reporting::report_printer::ReportPrinter;
use crate::reporting::report_renderer::ReportRenderer;
use crate::reporting::rule_explanation::RuleExplanation;
use crate::reporting::rule_listing::RuleListing;
use crate::reporting::run_report::RunReport;

// The table a person reads, and the rule listing beside it.
#[derive(Debug, Clone, Copy)]
pub struct TextReportRenderer {
    tool: &'static str,
}

impl TextReportRenderer {
    pub fn new(tool: &'static str) -> Self {
        Self { tool }
    }
}

impl ReportRenderer for TextReportRenderer {
    fn list(&self, explanations: &[RuleExplanation]) -> String {
        RuleListing::new(self.tool, explanations).render()
    }

    fn render(&self, report: &RunReport) -> String {
        let unconfigured: Vec<(String, String)> = report
            .unconfigured
            .iter()
            .map(|rule| (rule.name.to_string(), rule.requirement.to_string()))
            .collect();
        ReportPrinter::new(self.tool, report.files_scanned)
            .with_threshold(report.threshold)
            .with_rules(report.applied.clone(), report.skipped.clone(), unconfigured)
            .with_package_rosters(report.rosters.clone())
            .with_exclusions(report.exclusions.clone())
            .with_config_file(report.config_file.clone())
            .with_baseline(report.baseline.clone(), report.suppressed, report.stale)
            .with_fixed(report.fixed)
            .render(&report.offences)
    }
}
