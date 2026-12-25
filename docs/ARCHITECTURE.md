# Architecture

`cargo-stern4rust`, `cargo-grout4rust` and `cargo-shuck4rust` each read every
`.rs` file in a package, ask each of their registered rules what is wrong with
it, and print the answers in one table — or one JSON document — sorted by file.
They are three tools on one engine; see
[ADR-ThreeToolsOneEngine](ADRs/ADR-ThreeToolsOneEngine.md).

There is no metric. Unlike `crap4rust`, `iceberg4rust` and `grip4rust`, nothing
here is scored or thresholded against a formula: a rule is either satisfied or
it is not. That is why this repository has a `RULES.md` where those have a
`FORMULA.md`.

## The crates

The engine -- everything that decides a verdict but the rules -- lives in
`stern4rust-core` (`core/`, library `stern4rust`): `#![no_std]`, depending on
globset, proc-macro2, quote and syn only, and reaching the machine through five
ports it declares beside what they serve, in `source/`, `settings/`,
`settings/adoption/` and `reporting/`. Each tool's rules live in a crate of
their own, as free of technology as the engine: `stern4rust-rules`
(`rules/stern/`), `grout4rust-rules` (`rules/grout/`) and `shuck4rust-rules`
(`rules/shuck/`). The shell, `stern4rust-cli` (`cli/`, library
`stern4rust_cli`), implements them, parses the arguments, prints and decides the
exit code; each command (`tools/stern`, `tools/grout`, `tools/shuck`) is a
`main` handing the shell its tool. See
[ADR-TechnologyFreeCore](ADRs/ADR-TechnologyFreeCore.md).

The engine runs one tool at a time, injected as a `Tool` (`core/src/tool.rs`):
its name and version, its config file and baseline, the settings only it reads,
its fixers, what a run must have before it starts, and the `RuleSet` it builds
over the workspace -- what some rules need from every member, the names each
file reads or the traits that mark a type as data, is the tool's to work out.
`SternTool`, `GroutTool` and `ShuckTool` and their rule sets sit at the root of
their rules crates, beside the rules.

| port (`core`) | what it answers | implemented by (`cli`) |
|---|---|---|
| `SourceTree` | the `.rs` files under a root, in path order, `target/` and `.git/` left out; a file's text; whether a path exists; writing a repaired file back | `WalkdirSourceTree` |
| `WorkspaceReader` | the workspace, once a run: its root, whether it declares a workspace, each member's name, manifest, licence and declared dependencies | `CargoWorkspaceReader` (`cargo metadata --no-deps`, each member manifest read as TOML through `DependencyTables`) |
| `ConfigSource` | the tool's config file beside a manifest -- `stern4rust.toml`, `grout4rust.toml`, `shuck4rust.toml` -- if any | `TomlConfigSource` |
| `BaselineStore` | a baseline's counts, and keeping them | `JsonBaselineStore` |
| `ReportRenderer` | the report and the rule listing as text | `TextReportRenderer` (in `core`), `JsonReportRenderer` |

## Pipeline

```
cli: main ──▶ EntryPoint: Args ──▶ Invocation, the adapters, the renderer --format picks
                         │
core: Runner::run(&Invocation)
                         │
      ConfigSource ──▶ ConfigFile, PackageSections ──▶ Config ──▶ RuleRegistry
                         │
      WorkspaceReader ──▶ WorkspaceDescription ──▶ ManifestResolver ──▶ packages
                         │
      SourceTree::rust_files  (skips target/ and .git/, nothing else)
                         │
      SourceReader  ──▶ SourceFile   or  Offence
                         │
              ┌──────────┴──────────┐
       rule.check(file)     rule.check_workspace(&files)
              └──────────┬──────────┘
                     Vec<Offence>
                         │
          dedupe by content, sort by (file, line, rule), BaselineStore
                         │
      RunReport ──▶ ReportRenderer   (OffenceThreshold caps what prints)
                         │
cli: (RunOutcome, text) ──▶ println, exit code
```

The whole package is read before any of it is judged. Sixteen of the rules
answer questions about the *tree* rather than about a file, and one of them reports
offences against files that do not exist — see
[ADR-WorkspaceRuleSeam](ADRs/ADR-WorkspaceRuleSeam.md). Reading first also
removes an order dependency: results cannot vary with the order the walker
happened to return files in.

## Components

| Component | Responsibility |
|---|---|
| `Args` (cli) | clap surface, plus the argv fixup every cargo subcommand needs; builds the `Invocation` |
| `EntryPoint` (cli) | the composition root: parses, chooses the adapters and the renderer, runs, prints |
| `Invocation` | what the command line asked, in the core's terms |
| `Config` | what a run was asked to do, decoupled from how it was asked |
| `ManifestResolver` | package name → source root, over the `WorkspaceDescription`; also relativises paths |
| `DependencyTables` (cli) | one manifest's dependency entries as written -- plain and `[target.<cfg>]` tables, with each entry's workspace, version, features, default features and optional |
| `WalkdirSourceTree` (cli) | every `.rs` path under a root, minus `target/` and `.git/`; reads and writes files |
| `SourcePath` | a path as text, `/` its only separator -- the core's only path |
| `SourceReader` | path → `SourceFile`, or an `Offence` if it cannot be read |
| `SourceFile` | normalised contents: BOM stripped, `\r` stripped, path forward-slashed |
| `Rule` | the seam: `name`, `check` for one file, `check_workspace` for the set, `is_configured`, `requirement` for why it could not run, `explanation` for what it wants. No method has a default body, so every rule answers all six |
| `Tool` | one command: its names, files, settings, fixers, preconditions and the `RuleSet` it builds over the workspace |
| `RuleCatalog` | what a run makes of the tool's rule set: the rules it knows, applies, skips and leaves unconfigured |
| `RuleRegistry` | the rules a run applies, each asked of every file and of the tree |
| `Offence` | the currency every rule reports in |
| `OffenceThreshold` | how much of the report is printed |
| `RunReport` | everything a run has to say, before anybody chooses how to say it |
| `ReportPrinter`, `JsonPrinter` (cli) | the two renderings of a run, behind `TextReportRenderer` and `JsonReportRenderer` |
| `RuleExplanation` | what one rule wants, in the rule's own words |
| `RuleListing` / `JsonRuleListing` (cli) | the rule set as text or as a document -- no run behind it |
| `RunOutcome` | clean or rules-broken, turned into an exit code only by `main` |
| `RunFailure` | why a run could not judge anything, worded as the run has always worded it |

`src/finding/` is grouped into `model/` (what a rule reasons about) and
`parsing/` (what turns a file into it), with `tests/finding/` mirroring exactly.
`directory-file-count` decided that split too: the directory stood at 20 files.

`ItemNaming` in `parsing/` holds the identifier an item declares and the
source-line fallback for items that declare none. `TestFileParser`,
`RegistryParser` and `UnitTestFinder` each carried both; what they legitimately
differ on -- the wording around the name -- stays with each of them, because
every one of those strings sits inside an offence description that baselines are
keyed on.

A set of finders and parsers sits beside the rules in `src/finding/`, each
turning a file into the items one rule reasons about: `TestFileParser` (sections
and ordering), `RegistryParser` (strays in an `all_tests.rs` or `mod.rs`),
`UnitTestFinder` (tests and test machinery in the source tree),
`ImplementedTypeFinder`, `DeclaredItemFinder`, `FreeFunctionFinder`,
`ImplBlocks`, `QualifiedCallFinder`, `ModuleDeclarationFinder`,
`PublicEntryPointFinder` and `CallSiteFinder`. `PackageTree` models the
directory shape the tree-wide rules ask about.

A rule needs one only when the finding is worth testing on its own. The simplest
rules — `pure-traits`, `test-naming` — parse the file directly and keep the
whole answer in one place.

## Data model

`Offence` is the only currency. Every rule reports in it, so the report is one
table rather than one section per rule, and a new rule costs nothing in the
printer.

```rust
pub struct Offence {
    file: String,
    line: usize,
    rule: &'static str,
    description: String,      // what is wrong
    correction: String,       // what to do about it -- required
    subject: Option<String>,  // the thing it is about, named
    expected: Option<String>, // the correct text, where the rule knows it
}
```

`Offence::new` takes the five fields every offence has, `with_subject` and
`with_expected` add the other two, and each is read through an accessor of its
name.

`correction` is required while `subject` and `expected` are not, and the
asymmetry is deliberate: a rule that can say what is broken can always say how
to fix it, so an `Option` there would only ever be used to skip the half of the
report worth acting on. `subject` and `expected` are genuinely absent for some
offences — there is no "expected text" for a missing folder.

## Adding a rule

1. a file under its tool's crate, `rules/<tool>/src/rules/` (stern4rust groups
   its rules in `layout/`, `manifest/` and `source/`), implementing `Rule` —
   all six methods, since none of them has a default body. That includes
   `explanation`, so a rule cannot join the set without saying what it wants
   and what breaking it looks like; the crate's `tests/` mirrors `src/`
   exactly
2. a `pub mod` line in that group's `mod.rs`
3. an import and one entry in its tool's rule set --
   `rules/<tool>/src/<tool>_rule_set.rs` -- the single list the catalog's
   `selected` and `known_names` read
4. a mirrored test file in the crate's `tests/`, declared in its `mod.rs`
5. an `R<NNN>-ADR-<Name>.md` in `docs/ADRs/`, a row in `RULES.md` and a section
   in its tool's rules document

Nothing else in the tool changes. A rule does not walk, does not print, and does
not know which other rules exist. The rule-name list in its tool's
`tests/<tool>_rule_set_tests.rs` is the one place that has to agree, and it
fails loudly when it does not. A reader two tools need belongs in the engine.

## Analysis is AST-structural

Every rule works from `syn`'s syntax tree or from the normalised lines, never
from type resolution. The tool runs on any syntactically valid source whether or
not it compiles, and needs no build. The one consequence worth stating: plain
`//` comments never reach the AST, so `TestFileParser` folds the comment lines
above an item back into that item by hand — otherwise every documented test
reads as a spacing offence.

## Paths

Paths are relative to the package root and forward-slashed on every platform,
normalised once in `SourceFile` so no rule has to remember. The same
normalisation strips a leading BOM and the `\r` of CRLF line endings, which is
what lets the header rule compare exactly without failing on every file in a
Windows working copy.

## CLI layer

`main` does two things: hand argv to `EntryPoint`, and turn the `RunOutcome`
into an exit code -- or an `Err` into `stern4rust: {error:#}` and `1`. It is the
only place that knows `2` means "rule broken" rather than "tool failed", which
is what keeps the whole run reachable from a test without a process boundary.
`EntryPoint` parses the arguments, builds the `Invocation`, chooses the
adapters and the renderer, runs the core and prints what it says; the core
itself never prints.

`--rules` is the one path that returns before the pipeline above runs at all:
nothing is walked, read or judged, so it works in a checkout with no manifest
worth reading and cannot fail the way a run can.

## Related

- [RULES.md](RULES.md) — what each rule requires, and what it does not catch
- [ADRs/](ADRs/README.md) — the load-bearing decisions, `R` for rules
- [ADR-MachineReadableReport](ADRs/ADR-MachineReadableReport.md) — the report's shape
- [ADR-ExitCodeContract](ADRs/ADR-ExitCodeContract.md) — `0` / `1` / `2`
- [ADR-RulesExplainThemselves](ADRs/ADR-RulesExplainThemselves.md) — why the
  explanation lives on the rule
