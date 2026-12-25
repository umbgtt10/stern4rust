# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Changed
- stern4rust-core's files follow its folder tree as one DAG, as
  cargo-mudball4rust asks: no file imports its parent folder's own files and no
  folder's entries import each other in a loop. `traits/` is gone, each port
  beside what it serves. Files moved, nothing else: no rule judges differently
  and no test was removed. These public module paths changed (old -> new):
  - `stern4rust::traits::tool` -> `stern4rust::tool`
  - `stern4rust::traits::rule_set` -> `stern4rust::rule_set`
  - `stern4rust::traits::source_tree` -> `stern4rust::source::source_tree`
  - `stern4rust::traits::report_renderer` -> `stern4rust::reporting::report_renderer`
  - `stern4rust::traits::config_source` -> `stern4rust::settings::config_source`
  - `stern4rust::traits::workspace_reader` -> `stern4rust::settings::workspace_reader`
  - `stern4rust::traits::baseline_store` -> `stern4rust::settings::adoption::baseline_store`
  - `stern4rust::source_path` -> `stern4rust::source::source_path`
  - `stern4rust::source_file` -> `stern4rust::source::source_file`
  - `stern4rust::source_read_failure` -> `stern4rust::source::source_read_failure`
  - `stern4rust::source_write_failure` -> `stern4rust::source::source_write_failure`
  - `stern4rust::run_failure` -> `stern4rust::settings::run_failure`
  - `stern4rust::finding::parsing::shapes::type_shapes` -> `stern4rust::finding::parsing::type_shapes`
  - `stern4rust::finding::parsing::identifiers` -> `stern4rust::finding::parsing::syntax::identifiers`
  - `stern4rust::finding::parsing::inline_module` -> `stern4rust::finding::parsing::syntax::inline_module`
- Stage 2 runs cargo-mudball4rust, the dependency DAG, after cargo-shear and
  before dry4rust, against `mudball4rust-baseline.json`: no offence, only each
  crate's and the workspace's NCCD. `xtask` takes serge4rust 0.3.6; its single
  CRAP gate clears the coverage data before it measures, as `CrapGate::new`
  does since 0.3.4. CI installs cargo-mudball4rust.
- Stage 2 runs cargo-octopus4rust, the octopus structs, after cargo-shear and
  before mudball4rust, whose folder rule then measures the files its corrections
  create. No struct reaches a threshold, so there is no baseline file. `xtask`
  takes serge4rust 0.3.7 for its `OctopusGate`; CI installs cargo-octopus4rust.

## [grout4rust 0.3.0] - 2026-12-23

**grout4rust-rules** 0.3.0 and **cargo-grout4rust** 0.3.0, the thirteenth design
rule; the engine, the shell, stern4rust and shuck4rust are unchanged.

### Added
- grout4rust: `owned-state` ([R042](docs/ADRs/R042-ADR-OwnedStateRule.md)). A type
  owns the state it changes: no field of a struct or enum variant in `src/`
  holds a mutable reference. The borrow `returned-mutations` leaves alone in a
  plain constructor is reported once, at the field that stores it.

## [0.29.0] - 2026-12-12

Each tool's rules in a crate of its own: **stern4rust-rules** 0.29.0,
**grout4rust-rules** 0.2.0 and **shuck4rust-rules** 0.2.0, beside the engine,
**stern4rust-core** 0.29.0. A rule change now releases its tool alone.
cargo-stern4rust 0.29.0, cargo-grout4rust 0.2.0 and cargo-shuck4rust 0.2.0 run
exactly what they ran: every report over 26 repositories is byte-identical to
0.28.1's.

### Changed
- Each family's rules, its tool and rule set, its fixers and the readers only
  it uses leave the engine for `rules/stern`, `rules/grout` and `rules/shuck`,
  laid out by meaning: grout's dependency analysis in `dependencies/`, each
  crate's rules in `rules/`. The engine keeps the runner, settings, baselines,
  reporting, `readable-source` (now `stern4rust::readable_source_rule`) and the
  readers two or more tools share.
- The engine's tests run a probe tool whose rules report what the runner handed
  them; what a real rule makes of it is tested in its tool's crate, and the
  invariants over every rule's explanation run in each family's.
- Every crate pins the engine, the shell and its rules crate exactly; the
  commands take the engine through them.
- The stage gates: a technology-free gate per crate that holds rules,
  cargo-mutants over `core/src` and `rules/*/src`.

### Added
- `grout4rust`'s tool tests: a dependency holder and a marker trait another
  member declares, each with a control.
- `run_hands_each_package_its_root_within_the_workspace`.

## [0.28.1] - 2026-12-12

cargo-grout4rust 0.1.1 and cargo-shuck4rust 0.1.1 name their own version.

### Fixed
- `cargo grout4rust --version` and `cargo shuck4rust --version` printed
  0.28.0, the engine's version: their tools live in `stern4rust-core`, and each
  read the crate's version where it was built. A tool now takes its version
  from the command that runs it (`SternTool::new(version)`, and so for
  `GroutTool` and `ShuckTool`). The engine and the shell move to 0.28.1 with
  them, every command pinning both exactly; nothing a rule finds changes.

## [0.28.0] - 2026-12-12

stern4rust becomes three tools on one engine: **cargo-stern4rust** keeps the
shape and the style of a workspace (21 rules), **cargo-grout4rust** takes its
design (12) and **cargo-shuck4rust** its tests and their reach (7). Every rule
keeps its name, its ADR and its behaviour; only the command that runs it moved.
**A repository adopting it splits its configuration and its baseline by rule**:
a skip of `injected-time` moves to `grout4rust.toml`, a baseline entry for
`constructor-injection` to `grout4rust-baseline.json`, and stern4rust refuses
the rules it no longer has as unknown. See
[ADR-ThreeToolsOneEngine](docs/ADRs/ADR-ThreeToolsOneEngine.md).

### Changed
- cargo-stern4rust runs twenty-one rules: `readable-source`, `header`,
  `tests-layout`, `test-free-source`, `module-registry`, `imported-paths`,
  `registry-completeness`, `directory-file-count`, `directory-subfolder-count`,
  `test-file-name-postfix`, `paired-test-file`, `declared-by-name`,
  `ordered-imports`, `spdx-matches-manifest`, `workspace-dependencies`,
  `named-subject`, `ordered-impl-functions`, `distinct-tuple-elements`,
  `leading-constants`, `shared-constants` and `distinct-dev-dependencies`.
  `--fix` repairs `leading-constants` and `ordered-impl-functions`.
- `data-traits` is grout4rust's: stern4rust refuses it in `stern4rust.toml`,
  naming the tool that reads it, as every tool refuses a setting another reads.
- Every report heading, rule listing and failure names the tool that said it;
  "no rules are configured" names `--header-file` only where it enables a rule.
- The command line's library is its own crate, **stern4rust-cli** 0.28.0, the
  shell the three commands share; cargo-stern4rust is a `main` over it. Every
  command pins **stern4rust-core** and stern4rust-cli exactly.
- The forty rules stay in stern4rust-core for this release, each tool's beside
  its rule set under `core/src/rules/`; moving each family to a crate of its own
  is held for the owner (OPEN_POINTS.md).
- The engine takes a `Tool`: its name, version, config file and baseline, the
  settings only it reads, its fixers, its preconditions and the `RuleSet` it
  builds over the workspace. `RuleCatalog` is an instance over a rule set;
  `Config` no longer carries the workspace's analyses.

### Added
- **cargo-grout4rust** 0.1.0: `constructor-injection`,
  `injected-dependencies`, `records-and-objects`, `record-home`,
  `immutable-returns`, `returned-mutations`, `pure-traits`, `injected-time`,
  `owned-functions`, `single-implemented-type`, `typed-errors` and
  `implemented-in-one-file`, configured in `grout4rust.toml`, with
  `data-traits`.
- **cargo-shuck4rust** 0.1.0: `arrange-act-assert`, `behaviour-tests`,
  `test-file-structure` (and its `--fix`), `test-naming`, `timeless-tests`,
  `tested-public-api` and `public-or-private`, configured in
  `shuck4rust.toml`.
- `readable-source` runs in every tool: a file a tool cannot read is reported by
  whichever tool met it.
- One rules document per tool: `docs/STERN4RUST_RULES.md`,
  `docs/GROUT4RUST_RULES.md` and `docs/SHUCK4RUST_RULES.md`; `docs/RULES.md`
  says which rule is whose, and its table gains the `behaviour-tests` row it
  lacked.

## [0.27.1] - 2026-12-07

`constructor-injection` takes more data as data, and sees a factory that hands
a part into another crate's type. A repository may find baseline entries it no
longer needs, reported as stale.

### Changed
- `constructor-injection` takes more parameters as the data they carry: a
  container the workspace declares (a trait with an associated `Item`, as
  `Iterator` has), serde's `Serializer` and `Deserializer`, and a trait
  another crate declares that `stern4rust.toml` names in `data-traits`. And it
  recognises a factory handing a part into another crate's type that the
  returned type holds through its fields, however deep. A repository may find
  baseline entries it no longer needs, reported as stale.

### Added
- `data-traits` in `stern4rust.toml`: the traits another crate declares whose
  parameters carry data -- `ConfigFile::data_traits`, `Config::data_traits`,
  `ValueMarkers::with_data` and `is_data`.
- `DependencyHolders::holds_type`, `HandedParameters::names` and `targets`, and
  `ReturnedParts`, what a function's return type composes -- the rule's
  reading of factories, moved to a type of its own.

## [0.27.0] - 2026-12-07

`constructor-injection`, the fortieth rule: a dependency enters a type through
its constructor. **A repository that passed under 0.26.0 may fail:** a baseline
adopts it, as for any rule.

### Added
- `constructor-injection`: in `src/`, no inherent method, associated function,
  free function or trait-declared method takes a dependency on each call. A
  dependency is a parameter whose type is a seam bounded by a trait that says
  what a part does -- not a value trait or marker, a closure or a future
  (`Fn`, `FnMut`, `FnOnce`, `Future`), a conversion, an iteration or a byte
  stream (`Into`, `IntoIterator`, `Iterator`, `DoubleEndedIterator`,
  `ExactSizeIterator`, `Borrow`, `ToString`, `Read`, `Write`, `BufRead`, their
  async forms) or `?Sized` and `Unpin` -- or a record holding one, whichever
  member declares it. A constructor, a builder's methods, a factory -- a
  function whose return type holds a dependency or a type that holds one, or
  whose body hands the parameter into what it returns where that could hold
  it --, a trait's implementations
  (judged at the declaration), `main` and a function marked `main` or `task`
  are not judged.
- `ParameterSeams`, `DependencyHolders` and `HandedParameters` in
  `finding/parsing/dependencies/`; `Config::dependency_holders`, read once from
  the whole workspace; `SeamTypes::innermost` and `SeamTypes::traits`.

### Changed
- `HeaderSource` is built with its source tree (`HeaderSource::new(tree)`) and
  `read` takes the path alone.

## [0.26.0] - 2026-11-29

`public-or-private` reaches every item: `pub(crate)` and its siblings are
refused on types, traits, functions, modules and imports, as they were on
methods. **A repository that passed under 0.25.0 may fail:** a baseline adopts
it, as for any rule. The set is the same thirty-nine rules.

### Changed
- `public-or-private` judges every item in `src/`, not a method alone: an item
  is `pub` or private. A struct, enum, union, union field, trait, trait alias,
  type alias, free function, static, module, import, `extern crate`, foreign
  item, associated constant or type, or a constant in an inline module, is an
  offence where it is `pub(crate)`, `pub(super)`, `pub(self)` or `pub(in ...)`.
  The correction offers `pub` with tests where another file under `src/` names
  the item, private where none does, and for an import, taking it from where it
  is declared. A file's top-level constants, a struct's fields and everything
  but a method in `lib.rs` or `mod.rs` stay with `shared-constants`,
  `records-and-objects` and `module-registry`, which judge them already. **A
  package that passed may fail:** a baseline adopts it, as for any rule. What
  the rule reports of a method is unchanged.

### Removed
- `just sync` and `cargo xtask sync`: stage 1 no longer starts with
  `cargo update`. `just ripe` plans each compatible move and the round applies
  it under both stages; a blind sync inside them moved more than the upgrade
  being checked.

## [0.25.0] - 2026-11-28

**Breaking, for the libraries:** `stern4rust-core` takes and returns syn 3's
types, and `cargo-stern4rust`'s library toml 1's -- `DependencyTables::declared`
takes toml 1's `Table`. The command gets a smaller build, one syn and one
winnow where it compiled two of each, and nothing else: the rule set is the
same thirty-nine, and what they report, text and JSON, is byte for byte the
same. The rest is how this repository runs its gates.

### Changed
- `stern4rust-core` parses with syn 3 (`3.0.10`) in place of syn 2, so a build
  of the command compiles one syn rather than two. What every rule reports is
  unchanged: the command's output, text and JSON, is byte for byte the same
  before and after over `beggar`, `faction`, `cartel` and this repository,
  with each one's `stern4rust.toml` and with every rule applied in every
  package. **Breaking, for the library:** a function taking or returning one
  of syn's types takes or returns syn 3's.
- `cargo-stern4rust` reads `stern4rust.toml` and the manifests with toml 1
  (`1.2.3`) in place of 0.9, so a build of the command compiles one winnow
  rather than two. What it reads and what it says are unchanged: over the same
  four workspaces, over a workspace whose manifests carry every dependency
  table, and over a `stern4rust.toml` with a syntax error, an unknown key, a
  value of the wrong type and an unclosed table, its output and the error it
  prints are byte for byte the same. **Breaking, for the library:**
  `DependencyTables::declared` takes toml 1's `Table`.
- Stage 2's gates come from [serge4rust](https://crates.io/crates/serge4rust)
  0.3.3, the family's gates as a library. `xtask` keeps `main.rs`, which
  configures them with this repository's constants, and the own-rules gate,
  ported onto serge4rust's `Gate` and `CommandRunner` with its tests, a run that
  could not finish its `CouldNotRun`; its own copies of the other gates, the
  stage, the command runner, the failures, the crap report and the commit
  scoring are gone, and with them serde, serde_json and syn from its manifest
  and tempfile from the workspace. The verdicts do not move. Where a gate's
  tool could not run, every gate now says how it ended alike, `could not run,
  exit code 2` or `could not run, terminated by signal`, and a lone crappy
  function is one, not functions.
- `[workspace.metadata.ripe4rust]` names the gates an upgrade must pass,
  `just stage1` and `just stage2`, and the library others build against,
  `stern4rust-core`; `just ripe` plans the upgrades.
- The repository builds on Rust 1.100.1, pinned in `rust-toolchain.toml`, where
  it built on 1.99.1. The published crates are unaffected: they still need Rust
  1.85 or later.

## [0.24.0] - 2026-11-18

### Changed
- `injected-dependencies` takes a type parameter bounded by a *value marker* for
  data, as it takes one bounded by the value traits: a value marker is a trait a
  member of the workspace declares with no items, its every supertrait a value
  trait or another value marker -- `trait PeerId: Copy + Eq + Debug + Send {}`.
  A constructor computing a field of such a parameter, `Offer::of` reading
  `from: P` from a message, was reported as building a dependency. The markers
  are read from every member once, so one member's marker bounds another's
  parameters.
- **Breaking, for the library:** `InjectedDependenciesRule::new` takes the
  workspace's `ValueMarkers`, `SeamTypes::of` takes them beside the generics,
  and `Config` carries them, `value_markers`.

## [0.23.0] - 2026-11-14

### Fixed
- `tested-public-api` and `public-or-private` count a call's arguments inside
  a macro without its trailing comma. `combine(first, second,)` -- as rustfmt
  lays out a long call one argument a line, inside an `assert_eq!` as anywhere
  -- counted three, so `combine/2` read as never called.
- `test-free-source`, `module-registry` and `tests-layout` name an attributed
  item they have no name or kind word for -- an impl block, an import, an
  `extern` crate or block, a macro, a trait alias, a union -- by its first line
  of code. They
  quoted the line its span starts on, which for a gated item is the gate: every
  `#[cfg(test)] impl` read "the `#[cfg(test)]` `#[cfg(test)]`".

### Changed
- What builds into the library leaves out every kind of item a `#[cfg(test)]`
  sits on -- a function, a constant, a static, a trait, an alias -- as it left
  out a module, an impl, a struct and an enum. The rules reading it --
  `record-home`, `records-and-objects`, `injected-dependencies` and
  `behaviour-tests`, through the type shapes and the package surface -- no
  longer take a test-only one for library code.
- `owned-functions` reads a test gate as every other rule does: an item under
  `#[cfg(any(test, ...))]` is test code, as one under `#[cfg(test)]` was.
- `injected-dependencies` follows a chain of locals eight deep, counting the
  locals alone, as its documentation says: a step into a call, a `?`, a field,
  a reference or parentheses no longer spends the budget. A chain of eight
  locals back to a parameter is passed in; seven was the most before.

## [0.22.0] - 2026-11-14

### Changed
- `imported-paths` judges a pattern as it judges a call: the path a
  tuple-struct, struct or unit pattern carries -- in a `match` arm, an
  `if let`, a `let ... else`, a parameter and the pattern `matches!` holds --
  is reported when written in full, `syn::Item::Fn(item) =>` with the
  correction `use syn::Item;` and `Item::Fn`. A type qualifier and one imported
  segment pass, as in a call. Measured over the family before it was chosen:
  58 offences in eight repositories, none in this tool's tree.
  ([R008](docs/ADRs/R008-ADR-ImportedPathsRule.md))
- `imported-paths` reads the body of a macro outside the standard family where
  it reads as code: as a list of expressions, as `prop_assert_eq!` holds, else
  its brace groups that parse as blocks, as a `proptest!` test's body and the
  arms of `tokio::select!` are. `quote!` and its kind, and the compiler's
  built-ins whose body is tokens or text, are never read. Measured over the
  family: 11 offences in three repositories, all in tests.
  ([R008](docs/ADRs/R008-ADR-ImportedPathsRule.md))
- `imported-paths` judges a macro's own path as a function's: `std::vec![...]`,
  `serde_json::json!(...)` and `tokio::select!` are reported, with the import
  that replaces them -- add `use serde_json::json;` and call `json!`. A macro
  by its name alone, or through one imported segment, passes. Attributes and
  derives are no bang invocation and are untouched. Measured over the family:
  1046 offences in nine repositories, 620 of them `std::vec!`. The rule's
  summary now says what it covers: anything the file names.
  ([R008](docs/ADRs/R008-ADR-ImportedPathsRule.md))

## [0.21.0] - 2026-11-13

### Fixed
- `imported-paths` checks the arguments of the standard macros -- `assert!`,
  `assert_eq!`, `vec!`, `format!`, `matches!` and the rest of the family
  `behaviour-tests` reads -- as the code they are. A call or a type reached
  through a path inside one, or inside one nested in another, is reported at
  its own line; `syn` had kept them as unparsed tokens, so a test file's
  assertions went unchecked. A macro's own path, the body of any other macro,
  and the pattern `matches!` holds -- a pattern, judged nowhere -- are still
  left alone.
  ([R008](docs/ADRs/R008-ADR-ImportedPathsRule.md))

## [0.20.1] - 2026-11-02

### Fixed
- `behaviour-tests` counts a call through a path to a trait method the
  package writes by hand -- `Config::from(args)` beside a hand-written
  `impl From<Args> for Config` -- as behaviour, as it already counted the
  same method called on a value. A test converting a record through such an
  impl is no longer reported.
- A file reads every path a serde attribute spells as a string --
  `with`, `remote`, `from`, `into`, `try_from`, `default`, `getter`,
  `serialize_with`, `deserialize_with`, `skip_serializing_if`. `record-home`
  no longer calls a serde mirror named only by `#[serde(with = "...")]` in its
  consumer "used nowhere", and so no longer asks for it to be moved back out.

## [0.20.0] - 2026-11-02

### Added
- `behaviour-tests`, the thirty-ninth rule: a test under `tests/` that names a
  record of its package and calls nothing of it but records' accessors and
  derived traits is reported -- it tests the compiler. A type writing a trait
  method by hand is not a record here, helpers and local methods of the test's
  file are followed, and a macro outside the standard family counts as
  behaviour. On by default.
  ([R040](docs/ADRs/R040-ADR-BehaviourTestsRule.md))

### Changed
- The tests of `OutputFormat`, `MemberKind` and `OffenceOrder` -- derives
  alone, seven of them -- give their checks to the behaviour that relies on
  them: `--format text` and an unknown format to `Args`' tests, the order of
  two offences on one line to `Offence`'s, a `pub fn` before a constructor to
  `ordered-impl-functions`'.

## [0.19.0] - 2026-10-28

The tool's behaviour and command line are unchanged -- its stdout, stderr and
exit codes are compared byte for byte against 0.18.0 -- with two exceptions:
a `.rs` file whose name is not UTF-8 now fails the run, naming the file, where
0.18.0 judged it under a lossy name; and a `--manifest-path`, `--header-file`
or `--baseline` that is not UTF-8 fails the run naming the flag, where 0.18.0
used it. The repository splits into a technology-free core and a cli crate
(`docs/history/[IMPLEMENTED] CORE_CLI_SPLIT.md`, and
[ADR-TechnologyFreeCore](docs/ADRs/ADR-TechnologyFreeCore.md)), which changes
how the library is packaged and much of its API.

### Added
- Stage 2 gains a first gate, "Technology-free core": the core's manifest may
  name only `globset`, `proc-macro2`, `quote` and `syn`, in any section; its
  crate root must carry `#![no_std]` and `#![forbid(unsafe_code)]`; and no file
  under `core/src` or `core/tests` may reach `std::{env,fs,io,net,os,process}`,
  the printing macros or the file-system methods of `Path`. dry4rust makes one
  run from the workspace root over both published crates' sources; the house
  rules hold all three members to them, and crap4rust, twin4rust and
  iceberg4rust measure both published crates.
- `.cargo/mutants.toml` scopes cargo-mutants to `core/src`, each mutant tested
  by core's own tests: 2,931 mutants.

### Changed (packages)
- `cargo-stern4rust` is now the command-line crate (`cli/`): the
  `cargo-stern4rust` binary and a library, `stern4rust_cli`. The rules'
  library `stern4rust` is published by a new package, `stern4rust-core`
  (`core/`); a dependent replaces `cargo-stern4rust` with `stern4rust-core`,
  and paths under `stern4rust::` stay for what remains there. Both crates
  share the workspace's version. The library is still not a public API
  ([ADR-LibrarySurfaceIsNotAnApi](docs/ADRs/ADR-LibrarySurfaceIsNotAnApi.md)).
- `settings::args::Args` moves to `stern4rust_cli::invocation::args::Args`
  and gains `invocation()`, the new `settings::invocation::Invocation` the
  core reads: what the command line asked, with the manifest's directory,
  where `stern4rust.toml` and a default baseline are looked for.
- `runner::Runner` is an object built over the core's five ports, below:
  `Runner::new(&dyn WorkspaceReader, &dyn SourceTree, &dyn ConfigSource,
  &dyn BaselineStore, &dyn ReportRenderer)`. `run(Args)`, which printed the
  report, and `run_reporting(Args)` are `run(&self, &Invocation)`, which
  returns the verdict and what the run has to say -- the report, the rule
  listing, or `--write-baseline`'s message, which it used to print. Printing
  it is `stern4rust_cli::invocation::entry_point::EntryPoint`'s, the
  composition root, which also strips cargo's repeated subcommand name,
  parses the arguments and chooses the adapters.
- `unsafe` code is forbidden in every member and target of the workspace,
  and the core's crate root says so too.
- `source_walker::SourceWalker` is gone: the new port
  `traits::source_tree::SourceTree` (`contains`, `read_source`, `rust_files`,
  `write_source`) is implemented on disk by
  `stern4rust_cli::system::walkdir_source_tree::WalkdirSourceTree`, and
  `--fix` writes its repairs through it.
- `source_reader::SourceReader` and `workspace_sources::WorkspaceSources` are
  objects over the tree, `new(&dyn SourceTree)` then `read`, and
  `settings::header_source::HeaderSource::read` takes the tree and the path.
- Paths in the library are `source_path::SourcePath`, text with `/` as its
  only separator, which cli converts to at the edge: `Invocation`'s,
  `Config`'s `baseline` and `config_file`, `ExclusionSet::apply`,
  `ExclusionOutcome` and `PackageTree`; `Exclusion::matches` takes the
  relative path as `&str`, and `SourceFile::file_name` is new. A file the tree
  cannot list or read fails with `source_read_failure::SourceReadFailure`, one
  it cannot write back with `source_write_failure::SourceWriteFailure`, each
  worded as before. The library no longer depends on walkdir.
- `settings::manifest_resolver::ManifestResolver` answers over the core's own
  `settings::workspace_description::WorkspaceDescription`, its members
  `settings::package_description::PackageDescription`s, which the new port
  `traits::workspace_reader::WorkspaceReader` (`describe`) hands it.
  `stern4rust_cli::system::cargo_workspace_reader::CargoWorkspaceReader`
  implements it over one `cargo metadata --no-deps` a run, where a run used to
  ask cargo six times, reading each member's manifest as written. `packages`,
  `declared_dependencies`, `workspace_dependencies`, `workspace_package_names`
  and `workspace_root` take the description where they took `Config`, the last
  two no longer fail, `workspace_root` and `ScannedPackage::root` are
  `SourcePath`s, and `relative_to` takes two. `Config::manifest_path` is gone:
  the manifest is the reader's. A workspace that cannot be described fails with
  `settings::workspace_read_failure::WorkspaceReadFailure`, in cargo's own
  words. `settings::dependency_tables` moves to
  `stern4rust_cli::system::dependency_tables`. The library no longer depends on
  cargo_metadata.
- `settings::config_file::ConfigFile` and `settings::package_config::PackageConfig`
  are plain objects, built by the new `ConfigFile::new` and
  `PackageConfig::new`, their paths `SourcePath`s, and no longer implement
  serde's `Deserialize`. `ConfigFile::load` is gone: the new port
  `traits::config_source::ConfigSource` (`load`) hands the core the file, read
  and parsed by `stern4rust_cli::system::toml_config_source::TomlConfigSource`,
  and one that cannot be read or understood fails with
  `settings::config_failure::ConfigFailure`, worded as before.
  `settings::package_sections::PackageSections::load` takes the source and the
  directory.
- `Baseline::{load, save}` are gone, and `Baseline::{new, counts}` are new: the
  new port `traits::baseline_store::BaselineStore` (`load`, `save`) keeps a
  baseline, as JSON on disk in
  `stern4rust_cli::system::json_baseline_store::JsonBaselineStore`, and one that
  cannot be read, understood, rendered or written fails with
  `settings::adoption::baseline_failure::BaselineFailure`, worded as before.
  `Baseline` no longer implements serde's traits. The library no longer depends
  on toml.
- What a run says is rendered behind the new port
  `traits::report_renderer::ReportRenderer` (`render`, `list`), from the new
  record `reporting::run_report::RunReport`: the table by the core's
  `reporting::text_report_renderer::TextReportRenderer`, the document by
  `stern4rust_cli::reporting::json_report_renderer::JsonReportRenderer`.
  `reporting::output_format` moves to `stern4rust_cli::invocation::output_format`,
  and `Config` loses `format`; `reporting::json_printer` moves
  to `stern4rust_cli::reporting::json_printer` and loses `print`, and the JSON
  half of `reporting::rule_listing::RuleListing` becomes
  `stern4rust_cli::reporting::json_rule_listing::JsonRuleListing`, so
  `RuleListing::render()` takes no format. `ReportPrinter::print` is gone, and
  `Offence` derives `PartialOrd` and `Ord` instead of serde's `Serialize`. The
  library no longer depends on serde, serde_json or clap.
- The library is `#![no_std]`, with `alloc`, and depends on globset,
  proc-macro2, quote and syn only: anyhow leaves it. `Runner::run`,
  `ManifestResolver::packages`, `PackageSections::{load, validate}` and
  `HeaderSource::read` fail with `run_failure::RunFailure` instead of
  `anyhow::Error`, and `Exclusion::new` and `ExclusionSet::new` with
  `settings::adoption::exclusion_failure::ExclusionFailure`. Every message
  reads as before, over the same cause.

### Changed
- `adoption` moves under `settings`: the baseline and the exclusions are
  `settings::adoption::{baseline, baseline_outcome, exclusion,
  exclusion_outcome, exclusion_set}`, so that the core's source keeps to
  five folders when its ports arrive in a sixth.

## [0.18.0] - 2026-10-27

Fourteen rules added, all on by default, so they move what this tool reports
about your code once it is released. A function returning a mutable reference, one
returning a tuple that repeats an element type, a module-level constant declared
after another item, a public one without a constants file and readers to share
it, a type implemented in more than one file, a method that is neither `pub`
nor private, an impl block out of order, a library function failing with a
string, a test reading a clock or waiting on a timer, and library code doing
either outside a port, a struct that is neither a record with public fields
nor an object with private ones, a record or data enum away from where its
users put it, a type building a part it declared as a trait, and a
dev-dependency repeating a dependency with nothing added become offences;
to adopt one later, add its name --
`immutable-returns`, `distinct-tuple-elements`, `leading-constants`,
`shared-constants`, `implemented-in-one-file`, `public-or-private`,
`ordered-impl-functions`, `typed-errors`, `timeless-tests`, `injected-time`,
`records-and-objects`, `record-home`, `injected-dependencies` or
`distinct-dev-dependencies` -- to `skip` in your `stern4rust.toml` once you install a version that knows
it. Two are fixable: `--fix` moves the constants and
reorders the impls.
And `--fix` now repairs only what the run applies: test files are left alone
where `test-file-structure` is skipped or not selected.

### Added
- **`immutable-returns`: a function does not hand out a mutable reference.** Any
  function in `src/` whose return type is, or structurally contains, a mutable
  reference -- `-> &mut T`, `-> Option<&mut T>`, `-> (usize, &mut [T])` -- is
  reported, one offence per function, with the correction to return the value or
  give the type a method that makes the change; for `-> &mut Self`, to take and
  return `self` by value. `&'static mut` is left alone, and so are trait impl
  methods (reported at the author's own trait declaration) and a returned
  callback's contract. `tests/` is exempt.
  [R028](docs/ADRs/R028-ADR-ImmutableReturnsRule.md)

  The rule is clean on this repository and on fifteen of the sixteen
  repositories in the family, and reports two offences in the other.
- **`distinct-tuple-elements`: a tuple in a return type repeats no element
  type.** Any function in `src/`, private or public, whose return type holds a
  tuple with two elements of one type -- `-> (u64, u64)`,
  `-> Option<(Instant, Instant)>`, `-> Vec<(usize, usize)>` -- is reported once,
  naming the tuple and the repeated type, with the correction to return a struct
  whose fields say which is which. Types are compared as written, lifetimes
  ignored and aliases unresolved, so `(Height, u64)` passes. Tuples of distinct
  types, a returned callback's parameter list and trait impl methods are left
  alone; `tests/` is exempt.
  [R029](docs/ADRs/R029-ADR-DistinctTupleElementsRule.md)

  The rule is clean on this repository and on seven others in the family, and
  reports 81 offences across the other eight.
- **`leading-constants`: a source file reads header, imports, constants, then
  everything else.** A module-level `const` or `static` in `src/` declared after
  any item that is neither an import nor a constant -- a struct, an impl, a
  function, a type alias, an inline module, a macro -- is reported once per file,
  at the first one, naming the item it follows. Imports and `mod` declarations
  are not judged, inline modules are not descended into, and registries and
  `tests/` are exempt.
  [R031](docs/ADRs/R031-ADR-LeadingConstantsRule.md)

  `--fix` repairs it, in packages that apply the rule: each misplaced constant,
  with its attributes and the comment directly above it, moves to the end of the
  constants group, straight after the imports when there is none, and nothing
  else moves. It declines a file with a `macro_rules!`, a constant or the leading
  item sharing a line with another item, and a file whose opening comment runs
  into its first item; those keep their offence, whose correction says why.

  The rule is clean on this repository and on six others in the family, and
  reports 134 offences across the other nine; `--fix` repairs all 134, and each
  repaired tree checks clean and is unchanged by `cargo fmt`.
- **`implemented-in-one-file`: a type's inherent impl lives in one file.** A
  type with inherent `impl` blocks in two or more files of its package --
  `impl<T> Store<T>`, `impl Store<u8>` and `impl crate::store::Store` all being
  `Store` -- is reported once, at its declaration, naming every file, with the
  correction to move the impls into the declaring file or split the type. A name
  declared in two or more files is read as alternatives, each implemented beside
  its own declaration. Where the impls sit in files a `#[cfg]` selects -- by
  their `mod` declaration, the file's own `#![cfg]`, or the impl -- the correction
  is a trait with a type per platform. Trait impls are left alone; `tests/` is
  exempt. [R026](docs/ADRs/R026-ADR-ImplementedInOneFileRule.md)

  The rule is clean on this repository and on twelve others in the family, and
  reports four types in the other three.
- **`public-or-private`: a function in an inherent impl is `pub` or private.**
  Each `pub(crate)`, `pub(super)`, `pub(self)` or `pub(in ...)` method of an
  inherent impl in `src/` is reported at its name. The correction reads the
  package's call sites, matched on name and arity: make it private where no
  other file calls it, make it `pub` and give it a test where one does, and
  implement the type in one file where its impl is spread. `pub(self)` is
  offered private; trait impls are left alone; `tests/` is exempt.
  [R025](docs/ADRs/R025-ADR-PublicOrPrivateRule.md)

  The rule is clean on this repository and on four others in the family, and
  reports 124 offences across the other eleven: 80 called from another file, 38
  in the four spread types, 6 that can simply be private.
- **`ordered-impl-functions`: an inherent impl lists constructors, then `pub`
  functions, then the rest.** Constructors -- no receiver, a return type naming
  `Self` or the impl's type, directly or wrapped -- come first, fewest parameters
  first; then every `pub fn`; then every other function; each group
  alphabetical, byte by byte, with constants and types ahead and `cfg`-gated
  twins kept adjacent. One offence per block, at the impl, naming the first
  member out of place. Trait impls are left alone; `tests/` is exempt.
  [R027](docs/ADRs/R027-ADR-OrderedImplFunctionsRule.md)

  `--fix` repairs it: whole members move, each with its attributes, doc comments
  and the comment directly above it, and only the lines between a block's
  braces change. It declines a block with a macro invocation among its items,
  two members on one line, or a comment standing free between two functions;
  those keep their offence, which says why.

  Every repository in the family had blocks out of order: 729 across sixteen,
  this one's 53 included, which `--fix` reordered in the change that built it.
  On a copy of each of the other fifteen, `--fix` repaired all 676, kept every
  file's lines -- only their order and the blank lines between them change --
  re-checked clean, and left `cargo fmt` nothing to do.
- **`typed-errors`: a library's public functions fail with an error type of
  their own.** A public function of the library target -- a `pub fn`, a `pub`
  method, every method of a `pub` trait, reported at the trait -- whose return
  type holds a `Result` failing with a `String`, a `&str` or a boxed
  `dyn ...Error` is reported at its name. The library target is `src/lib.rs` and
  every file its module declarations reach; a binary's files are left alone, and
  a harness or an `xtask` skips the rule in `stern4rust.toml`. Trait impls are
  left alone; `tests/` is exempt. [R030](docs/ADRs/R030-ADR-TypedErrorsRule.md)

  The rule reports 250 offences across the sixteen repositories of the family,
  five in every `xtask` it shares -- the gate trait, the stage, the command
  runner's two and the CRAP report parser. This repository's five take typed
  errors: `GateFailure`, `StageFailure`, `LaunchFailure` and `ReportFailure`,
  each saying itself exactly as the run reported before.
- **`shared-constants`: a module-level constant is private, or public and
  shared from a constants file.** A `pub const` in `src/` is reported when no
  other file reads it, when one does, and when two or more do but it sits beside
  a type or a function rather than in a file of imports, constants, statics and
  type aliases; `pub(crate)` and its kin are reported on their own. Readers are
  counted by name across every member of the workspace, `tests/` included, from
  an index the runner builds once and hands every package, so a run scoped to
  one member still sees the others. Statics, associated constants, registries
  and `tests/` are left alone, and a library read from other repositories skips
  it by name. [R032](docs/ADRs/R032-ADR-SharedConstantsRule.md)

  The rule reports 228 offences across the sixteen repositories of the family:
  19 constants nobody else reads, 61 one other file reads, 28 their own file and
  one other share, 70 shared from beside other items, 50 of restricted
  visibility. This repository has none.
- **`records-and-objects`: every struct is a record or an object.** In
  `src/`, a struct with no behaviour -- no inherent method but getters, plain
  constructors and `with_` steps, no impl of a trait outside a fixed list of
  value traits -- is a record: its fields are all `pub` and it has no
  accessors, being built by literal. A struct with behaviour is an object: its
  fields are all private. One offence per struct, at its name: a getter-only
  record, a record with a field that is not `pub`, an object with a field that
  is not private, naming the fields -- all of them up to three, the first two
  and a count beyond -- and a tuple struct's by position. Impls count wherever
  in the package they are. `pub(self)`, enum variants' fields, `tests/`,
  `benches/` and `#[cfg(test)]` code are left alone. The rule is the first in
  `rules/types/`. [R035](docs/ADRs/R035-ADR-RecordsAndObjectsRule.md)

  A census of the sixteen repositories of the family, 2026-10-24, counts 1,829
  structs: 328 records and 1,501 objects; 120 records with non-`pub` fields,
  104 getter-only and 96 objects exposing fields. This repository's 8
  records lost their 33 getters, 7 constructors and 16 `with_` steps, and the
  24 tests that called nothing else.
- **`record-home`: a record or a data enum lives where its users put it.** In
  `src/`, a record or an enum without behaviour is `pub`, in a file named after
  it, when the crate's public API names it, when nothing uses it, or when two
  or more files use it or any outside the crate's `src/` -- a test, another
  crate; otherwise it is private, inside the one file that uses it. A user is a
  file of the workspace naming the type, and the declaring file's own code; a
  binary target's types have no user in another crate, and it has no public
  API. One offence per type, at its name, naming the file it belongs in.
  [R037](docs/ADRs/R037-ADR-RecordHomeRule.md)

  A census of the family, 2026-10-24, finds 31 records and 18 enums to move out
  to a file of their own and 19 records and 4 enums into their only consumer.
  This repository had one of each: `MarkerPhase` moves out of
  `test_marker.rs` into `marker_phase.rs`, and `ScanTotals` into `runner.rs`,
  the one file using it, as a private struct. `TimeCall` and `TimeCallKind` move
  to `finding/model/time/`, beside `finding/parsing/time/`, to keep
  `finding/model/` within its twenty files.
- **`injected-dependencies`: a type does not build its own dependencies.** In
  `src/`, a field declared as a trait -- a `dyn Trait` or a trait-bounded type
  parameter, as it is or wrapped in a `Box`, `Rc`, `Arc`, `Option`, `Vec` or
  reference -- receives only what the caller passed in: a parameter, as it is
  or as `Some`, `Box::new`, `Rc::new`, `Arc::new`, `clone`, `Rc::clone`,
  `Arc::clone` or `into` of it, or its field; `None` or an empty vector; or a
  local bound to one of these, by name or by destructuring; or what only
  repackages them -- `?`, an `into_*` conversion, a function of the type's own
  handed nothing else. Judged in every constructor and `Default`,
  `From` and `TryFrom` impl, in what a constructor hands another constructor
  of its type, and in every `self.field = ...` elsewhere, once per field and
  method. A builder is left alone. [R038](docs/ADRs/R038-ADR-InjectedDependenciesRule.md)

  A census of the family, 2026-10-25, finds about 15 constructors building a
  part they declared as a trait. This repository had two,
  `RuleRegistry::from_config` and `RewriterRegistry::all`.
- **`injected-time`: time reaches production code through a port.** In the
  library target, a function reading a clock, waiting on a timer or racing one
  -- `timeless-tests`' calls, randomness aside -- is reported once, at its name,
  naming the first call, unless it implements a port -- a trait the package or
  a dependency declares, the adapter a test replaces. A standard trait's impl
  is reported; a binary's
  files, test code and a port's own default bodies are left alone. Meant to
  guard a core: a runtime workspace skips it at its root and the time-free
  package takes it back with `skip = []`.
  [R034](docs/ADRs/R034-ADR-InjectedTimeRule.md)

  The rule reports 168 functions across the sixteen repositories of the family:
  125 reading a clock first, 36 waiting on a timer, 7 racing one -- every one in
  the protocol repositories in their `system-tests`, the rest runtime. This
  repository has none.
- **`timeless-tests`: a test reads no clock and waits on no timer.** In
  `tests/`, `benches/` and the `#[cfg(test)]` modules of `src/`, a function --
  test or helper -- reading `Instant::now`, `SystemTime::now` or their `chrono`,
  `time` and `embassy_time` kin, an `elapsed()` off one, sleeping, racing a
  `timeout`, or drawing from `thread_rng`, `rand::random` or `OsRng` is reported
  once, at its name, naming the first call. Calls are resolved through the
  file's imports, a macro's arguments are read, a string literal is data, and a
  test on Tokio's paused clock may use `tokio::time`. A harness whose subject is
  real time skips it by name. [R033](docs/ADRs/R033-ADR-TimelessTestsRule.md)

  The rule reports 171 functions across the sixteen repositories of the family,
  127 tests and 44 helpers: 116 read a clock first, 50 wait on a timer and five
  race one. This repository has none.

- **`distinct-dev-dependencies`: a dev-dependency adds to the dependencies.** A
  `[dev-dependencies]` entry naming a crate `[dependencies]` already gives the
  tests, written the same way and adding nothing to it -- no feature it does not
  list, no default features it turns off, not a crate that is optional there --
  is reported once, against the manifest, with the correction to remove it. A
  `[target.'cfg(...)'.dev-dependencies]` entry is judged against `[dependencies]`
  and that target's dependencies, the target compared as written; an untargeted
  one beside a targeted dependency is left alone. A renamed dependency is matched
  on its key, which cargo requires both tables to share. A pair written unlike --
  one taken from the workspace, one spelled out, or two version requirements --
  is left alone. Read from the TOML, in every package, workspace or not; build
  dependencies are not judged. [R039](docs/ADRs/R039-ADR-DistinctDevDependenciesRule.md)

  The rule reports four entries across the ten repositories measured: `clap` and
  `syn` in `twin4rust`'s core, `clap` in `dry4rust`'s, and `clap` in this
  repository's, which the change before it removed. `slotgate`'s `tokio`,
  repeated to turn on `test-util`, adds a feature and is left alone.

### Changed
- **`RuleCatalog` composes the rule set; the registries take their parts.**
  `RuleRegistry::new` and `RewriterRegistry::new` are the registries' only
  constructors. `RuleRegistry::from_config`, `known_names`, `skipped_names`,
  `unconfigured` and `unconfigured_names` and `RewriterRegistry::all` move to
  `RuleCatalog` as `selected`, `known_names`, `skipped_names`, `unconfigured`,
  `unconfigured_names` and `rewriters`, `unconfigured` and its names now
  asked of the config rather than of a registry. Adding a rule is an entry in
  `RuleCatalog::all`.
- **`single-implemented-type` and `named-subject` count objects only.** A
  record or data enum whose only impls are value traits -- `Display`, `From`,
  `Default` and the rest of a fixed list -- is no longer a file's implemented
  type, so a record that prints itself may sit beside its consumer's subject,
  and does not name the file it is in. An empty `impl X {}` is not behaviour
  either. [R007](docs/ADRs/R007-ADR-SingleImplementedTypeRule.md),
  [R023](docs/ADRs/R023-ADR-NamedSubjectRule.md)
- **`returned-mutations` leaves a plain constructor storing a `&mut` alone.**
  A constructor whose whole body is `Self { params }` writes nothing through
  the borrow it keeps; the writes come later, through `&mut self`, which the
  rule never counted. Any other use of a `&mut` parameter is still reported.
  [R022](docs/ADRs/R022-ADR-ReturnedMutationsRule.md)
- **The library's objects keep their fields private and its records keep
  theirs open**, as `records-and-objects` asks. Every field of an object that
  had a public one -- `Offence`, `Args`, `ConfigFile`, the finding models and
  the rest -- is read through a getter named after it: a string as `&str`, a
  vector as a slice, a `Copy` value by value. `PackageConfig` is built with
  `with_header_file` and `with_skip`; `Offence` gains `with_file`, and the
  models built by literal gain constructors. The records -- `Config`,
  `RuleExplanation`, `UnconfiguredRule`, `OffenceOrder` and `RepeatedTuple` --
  have `pub` fields and no accessors, and are built by literal, `Config` over
  its `Default`: `RuleExplanation::new` is gone, and `ScanTotals`, which only
  the runner used, is the runner's own. `PackageRoster` holds `UnconfiguredRule` values instead of
  `(String, String)` pairs, and `ManifestDependency::in_manifest` takes
  `Option<&[Self]>`. The binary's behaviour is unchanged.
- `UnitTestFinder::is_cfg_test` and `is_test` are public, so `timeless-tests`
  reads a test module and a test function as `test-free-source` does.
- A package section's `skip = []` is that package's whole skip list, empty, and
  no longer falls back to the root's: a stated empty list and an absent key had
  read alike. It is how a package takes back a rule its root skips.
- The type walk `returned-mutations` carried privately is now
  `MutableReferenceSearch`, shared with `immutable-returns`, which can pass over
  `&'static mut`; the signatures it collected -- free functions, inherent methods,
  trait declarations, inline modules -- are `AuthoredSignatures`. No offence
  `returned-mutations` reports changed.
- The shape both type searches walk is `TypeWalk`, one level of a type's parts.
- `Offence::sort_key` returns an `OffenceOrder` -- file, line, rule, ordered
  exactly as the tuple was -- and `RuleRegistry::unconfigured` returns
  `UnconfiguredRule`s rather than `(&str, &str)` pairs: the two places this
  repository broke `distinct-tuple-elements`. The report's order and content are
  unchanged.
- How far a block reaches up over the comments above it, which `TestFileParser`
  carried privately, is `SourceFile::block_start`, shared with the constants'
  parser; the type an impl block is for is `ItemNaming::implemented_type`; and
  whether a file sits under a root and outside its registries, which the
  test-file rewriter and three test rules each carried a copy of, is
  `SourceFile::is_under`, asked by the new rule and fixer too. dry4rust's
  baseline drops the group the four copies made. No offence or repair changed.
- The signature searches `returned-mutations`, `immutable-returns` and
  `distinct-tuple-elements` share -- `AuthoredSignatures`,
  `MutableReferenceSearch`, `RepeatedTupleFinder`, `TypeWalk` -- moved to
  `finding::parsing::signatures`, to leave `finding/parsing/` room under
  `directory-file-count`. What they find is unchanged.
- The module-tree finders -- `GatedModules`, `ModuleDeclarationFinder` -- moved
  to `finding::parsing::modules`, beside the new `LibraryTarget`, and the module
  directory a file declares into is `ModuleDeclarationFinder::directory_of`.
- How a type is written for a reader is `TypeText`, shared by
  `distinct-tuple-elements` and `typed-errors`, and spaces a `+`.
  `AuthoredSignatures` gains `public` and `output`, and a rule judging return
  types hands `SourceItems::in_returns` what to look for and how to say it.
- `FixRefusal` gains `FreeComment` and `MacroInvocation`, and its `SharedLine`
  reads for any item, not only a constant. Where moved lines meet the lines that
  stay, both fixers drop the blank lines through `BlankLines`.
- **A manifest's dependencies are read in every table, with what each entry
  asks for.** `DependencyTables` reads one manifest: the three plain tables and
  each under `[target.<cfg>]`, and for every entry whether it takes from the
  workspace, its version requirement, its features, whether it keeps default
  features -- spelled `default-features` or `default_features` -- and whether it
  is optional, all carried by `ManifestDependency`, which gains `with_` steps
  for each and `table`. `ManifestResolver::declared_dependencies` reads every
  package's manifest, in a workspace or not. `workspace-dependencies` is handed
  the plain tables only, as before, so nothing it reports changed.
- The layout models -- `Section`, `TestFileItem`, `ConstantLayout`,
  `MisplacedConstant`, `FixRefusal` -- moved to `finding::model::layout`, to leave
  `finding/model/` room under `directory-file-count`.
- The impl blocks a type owns rather than a trait are `ImplBlocks::inherent`,
  shared by `implemented-in-one-file` and `public-or-private`; how a call names a
  function, `PublicEntryPointFinder::of_signature`, is public for the same
  reason.
- `--fix` runs its fixers through a `SourceRewriter` trait: each names the rule
  it repairs, and `RewriterRegistry` runs, for each file, those whose rule the
  package applies, each handed what the one before left -- so two fixers of one
  source file compose. `TestFileRewriter` and `LeadingConstantsRewriter`
  implement it, with `rewrite` a method rather than an associated function.
- **`--fix` reorders a test file only where the package applies
  `test-file-structure`.** A package that skips the rule, or a run that selects
  other rules with `--rule`, has its test files left as they are; before, the
  test-file rewriter ran on every `--fix`, against ADR-FixOnlyWhatIsSafe's first
  constraint. None of the family's repositories skips the rule or runs `--fix`
  from a script, so only a hand run with `--rule` sees the difference.

### Fixed
- **`test-file-structure` orders an attributed import by its path, not by its
  first attribute.** An import was named by the line its item began on, which
  for a gated import is its `#[cfg(...)]`, so it sorted by attribute text --
  above every plain `use` -- and the offence quoted the attribute. `cargo fmt`
  orders gated imports by path, under both style editions, so a file could
  satisfy one or the other but never both. The name is now the `use` line, read
  by the same function `ordered-imports` uses, which has read it so since
  0.10.3. A baselined offence keyed on an attribute goes stale.
  [R002](docs/ADRs/R002-ADR-TestFileStructureRule.md)
- **`test-file-structure` compares imports on their parsed path, as
  `ordered-imports` does.** It compared the line as written, lowercased, so the
  trailing `;` put `aaa::select4` above `aaa::select` and a leading `pub ` put a
  re-export above every `use` -- the 0.10.4 fix to `ordered-imports`, which never
  reached `tests/`. Both rules now judge a pair through `ImportPath::in_order`.
  [R002](docs/ADRs/R002-ADR-TestFileStructureRule.md)
- **An import's visibility is read off its path.** `pub(crate) use zed::Z;`
  was compared with `pub(crate) use zed` as its first segment, so both import
  rules asked for it above `use yak::Y;`, where `cargo fmt` leaves it below; any
  visibility, and an attribute sharing the `use` line, is now ignored, as `pub`
  was. [R019](docs/ADRs/R019-ADR-OrderedImportsRule.md)
- **Both import rules stand down where the style editions order a pair apart.**
  Segments of one case shape were taken to sort alike under 2021, 2024 and a
  plain sort; with digits, an underscore or a raw identifier they do not --
  2024 sorts by version (`item2` before `item10`, `x_9` before `x_10`, `a_b`
  before `aB`, `rad` before `r#ref`) where 2021 compares bytes. Such a pair now
  stands down like a case divergence; one the editions order alike, as `select`
  against `select4`, is still judged.
  [R019](docs/ADRs/R019-ADR-OrderedImportsRule.md)

  No repository in the family changes with any of these four: the ten measured
  were clean before and after, the one known case having been worked around.

## [0.17.0] - 2026-10-19

One rule added, and it is on by default, so it moves what this tool reports
about your code. A free function beside a type, a trait or an impl block becomes
an offence on upgrade; to adopt it later, add `skip = ["owned-functions"]` to
your `stern4rust.toml` before you next install.

### Added
- **`owned-functions`: a file with a subject owns its functions.** A source file
  that declares a struct, an enum or a trait, or holds an impl block, holds no
  free function -- at module level, in an inline module, or nested in another
  function. One offence per function, with the correction saying where it goes:
  into the subject's impl as an associated function when the impl calls it or it
  names the subject, otherwise into a file of its own. Beside a trait only a
  file of its own is offered. Functions something requires to be free -- an
  `#[embassy_executor::task]`, `#[panic_handler]`, `#[no_mangle]` and the like,
  `extern "..."` functions -- and `main` in an entry file are left out, and so
  are files of functions alone. `tests/`, `lib.rs`, `mod.rs` and `build.rs` are
  exempt. [R024](docs/ADRs/R024-ADR-OwnedFunctionsRule.md)

  The rule is clean on this repository and on `etheram-core`, `beggar`,
  `slotgate` and `twin4rust`, and reports 170 offences across the other eleven
  repositories in the family.

### Changed
- `ImplementedTypeFinder` takes the types its impl blocks are for from the new
  `ImplBlocks`, and the descent into inline modules that `ImplBlocks` and
  `pure-traits` would each have carried is `InlineModule::flatten`. No offence a
  rule reports changed.

## [0.16.0] - 2026-10-19

One rule added, and it is on by default, so it moves what this tool reports
about your code. A source file not named after its subject becomes an offence on
upgrade; to adopt it later, add `skip = ["named-subject"]` to your
`stern4rust.toml` before you next install.

### Added
- **`named-subject`: a source file is named after its subject.** The subject is
  a type the file implements, as `single-implemented-type` counts them, or with
  none, one of the traits and types it declares. The file's stem must be the
  type's name, underscores and case aside, or its last whole words, so
  `loopback/src/driver.rs` holding `LoopbackDriver` passes and `listener.rs`
  holding `UdpListenerTask` does not. One offence per file, with the file to
  rename to. `lib.rs`, `main.rs`, `mod.rs`, `build.rs`, `tests/`, `benches/`,
  `examples/` and `src/bin/` are exempt, and a file of functions alone has
  nothing to be named after. It closes the gap `single-implemented-type` left
  open: a file named after a data type whose behaviour lives in a companion.
  [R023](docs/ADRs/R023-ADR-NamedSubjectRule.md)

  The rule is clean on this repository and on `etheram-core`, `beggar`,
  `braintax4rust`, `grip4rust`, `iceberg4rust`, `slotgate` and `twin4rust`, and
  reports 57 offences across the other eight repositories in the family.

### Changed
- `single-implemented-type` reads "named after" as `named-subject` does, so the
  two rules agree on which type a file is about: `UdpListener` is the subject of
  `listener.rs`, and a companion declared above it is the type to move. No
  baselined offence in the family moves beyond what 0.15.0 moved.
  [R007](docs/ADRs/R007-ADR-SingleImplementedTypeRule.md)

### Fixed
- **A suggested file keeps an acronym in capitals as one word.**
  `single-implemented-type` asked for `HTTPServer` to move into
  `h_t_t_p_server.rs`; it now says `http_server.rs`. The correction is not part
  of an offence's fingerprint, so no baseline changes.

## [0.15.0] - 2026-10-19

One rule changes which offence it reports, not how many. Where a
`single-implemented-type` offence is baselined against a file's own subject --
the type the file is named after, declared below a companion -- the entry goes
stale on upgrade and the companion is reported as new. Move the companion, or
re-record the baseline, when you install.

### Fixed
- **`single-implemented-type` names the type to move, not the file's own
  subject.** The first implemented type in a file was taken as its subject, so a
  companion declared above the subject was never named: the subject was reported
  instead, with the correction to move it into the file it was already in.
  `etheram-ibft-embassy`'s `wire_client_request.rs` declares `WireTransaction`
  above `WireClientRequest`, and the rule asked for `WireClientRequest` to move
  into `wire_client_request.rs`. The subject is now the implemented type the
  file is named after, wherever it stands, and every other one is reported. A
  file with no type named for it keeps the old reading. The rule reports as many
  offences as before, on the same files.
  [R007](docs/ADRs/R007-ADR-SingleImplementedTypeRule.md)

### Changed
- The repository builds on Rust 1.99.1, pinned in `rust-toolchain.toml`, so
  neither a machine's default compiler nor CI's `stable` changes what the gates
  run on unannounced. The published crate is unaffected: it still needs Rust
  1.85 or later.

## [0.14.0] - 2026-10-10

One rule added, and it is on by default, so it moves what this tool reports
about your code. A `&mut` parameter in `src/` becomes an offence on upgrade; to
adopt it later, add `skip = ["returned-mutations"]` to your `stern4rust.toml`
before you next install.

### Added
- **`returned-mutations`: a function returns its output; it does not write it
  through a `&mut` parameter.** Any parameter in `src/` whose type is, or
  structurally contains, a mutable reference is reported against that
  parameter, with the correction to return the new value instead. The type is
  walked through references, tuples, slices, arrays and angle-bracketed generic
  arguments. A constructor that stores the borrow is reported like any other
  parameter. [R022](docs/ADRs/R022-ADR-ReturnedMutationsRule.md)

  Three things are left alone, because the edit does not live there:

  - **`&mut self`** -- the one mutating channel the house standard keeps.
  - **Trait impl methods** -- `impl Display` takes `&mut Formatter` because
    `Display` says so. Where the trait is your own, the `&mut` is reported once,
    at the declaration.
  - **Callback contracts** -- `impl FnMut(&mut T)` and `fn(&mut T)` describe the
    callback's parameters, not the function's.

  `tests/` is exempt. The rule is clean on this repository and on `slotgate`,
  and reports 43 offences across the other `*4rust` tools, which adopt it with
  this release. The other repositories in the family skip it for now.

### Changed
- Stage 2 gains a fifth gate, `cargo dry4rust`, second after the own-rules
  check: no duplicated code in `core/src` beyond `dry4rust-baseline.json`, the
  duplication already there when the gate arrived, counting units of 25 AST
  nodes or more. It caught the new rule copying `pure-traits`' `check` before
  release.
- What it caught is shared rather than copied. `InlineModule::items` replaces
  five private copies of the same inline-module accessor, and
  `SourceItems::offences` carries the `src/` guard, the parse and the
  find-then-judge that `pure-traits` and `returned-mutations` each repeated. No
  offence a rule reports changed.

### Fixed
- **`--fix` no longer duplicates the end of a multi-line string constant.**
  `TestFileParser` folds the comment lines directly above an item into it, and
  it walked upwards over any line starting with `//` -- including the
  continuation lines of a string literal above, which the `HEADER` fixture most
  test files share has. The constant below claimed those lines too, and the
  rewrite printed them twice, in every such file, whether or not it had
  anything to fix; the code still compiled, because the duplicates read as
  comments. The walk now stops at the item above. 0.13.0, the release before
  this one, has the bug. Detection was unaffected, so `test-file-structure`
  reported nothing on the files `--fix` was corrupting.

## [0.13.0] - 2026-08-29

One rule changed, and it moves what this tool reports about your code. Every
test file with two or more constants separated by blank lines becomes an
offence on upgrade. `--fix` repairs all of it, and repaired twelve files in
this repository.

### Changed
- **`test-file-structure`: constants pack like imports.** The spacing split is
  now between lists and bodies rather than between imports and everything else.
  Imports and constants are both runs of one-line declarations, read by scanning
  down a column, where a blank line between entries doubles the height of the
  list and says nothing about it. Helpers and tests are multi-line bodies, where
  the gap is the only thing marking where one ends and the next begins.

  The count stays exact in both directions, so a blank line between two
  constants is now an offence for the same reason its absence between two tests
  already was.

  The packing is per section rather than per constant, and the "runs of
  one-line declarations" argument is not true of every constant. Two shapes pay
  for it, and both are worth seeing before you upgrade:

  - **A multi-line constant** is packed against its neighbour like any other.
    Two six-line JSON fixtures in this repository's own `crap_gate_tests.rs`
    now meet as `}"#;` immediately above `const CRAPPY_REPORT: &str = r#"{`,
    with no boundary between two blocks that each span a third of a screen.
  - **A constant introduced by a comment** has that comment folded into it by
    `TestFileParser`, so the comment now runs on from the constant above and
    reads as a trailing note on it. Imports never carry comments, so the shape
    had no equivalent while they were the only packed group.

  A constant continued across indented lines is unaffected in practice. The
  refinement that would separate single-line constants from the rest is
  described in [R002](docs/ADRs/R002-ADR-TestFileStructureRule.md) and is not
  implemented.

  `Section::blank_lines_between_entries` is the single source, so the `--fix`
  rewriter followed without a second change. [R002](docs/ADRs/R002-ADR-TestFileStructureRule.md)

## [0.12.0] - 2026-08-24

How the gates are run, and where the crate lives. No rule changed, so nothing
this tool reports about your code moves. Minor rather than patch because the
published crate moved to `core/` and the repository became a workspace.

### Added
- `xtask/`, a real crate replacing the stage 2 PowerShell script. Each of the
  four gates is a `Gate` implementation constructed against a `CommandRunner`
  trait, so the argument lists and failure messages are covered by 64
  integration tests rather than being unobservable shell. It is a workspace
  member and the own-rules gate covers it -- the crate that runs the gates is
  held to the rules this tool exists to enforce.
- `.github/workflows/ci.yml`: both stages on Ubuntu, Windows and macOS, for
  every pull request and every push to `main`. CI runs `just stage1` /
  `just stage2` -- the same two commands a developer runs -- so there is no
  second definition of the gates to drift out of step.

### Changed
- Gates run through `just stage1` / `just stage2` on all three platforms.
- **The repository is a workspace: `core/` holds the published crate, `xtask/`
  runs the gates.** The split is load-bearing rather than tidy-minded. While the
  crate sat at the repository root, its package directory *was* the repository
  root, so a scan of the package walked `xtask/tests/**` and reported its test
  functions as living "in the source tree" -- files belonging to a different
  package entirely. `--package` does not narrow it, because the scope is the
  directory.

  The published crate is unaffected: same name, same lib name, same binary, and
  `cargo package` still verifies.
- **The own-rules gate runs first rather than last.** Its corrections are
  renames, file moves and directory splits, so a layout it is about to reject is
  one the other three would have measured for nothing -- the same reason every
  sibling repository puts `stern4rust` ahead of the rest. It earned the position
  on its first run there, catching a misordered test in `xtask`.
- The own-rules gate passes `--package` to the tool. The workspace root is a
  virtual manifest, which names no single package, so the tool refuses to guess.
  Two flags that look alike now sit either side of the `--`: cargo gets `--bin`
  to choose what to build, the tool gets `--package` to choose what to read.
- Three tests in `core/tests/settings/manifest_resolver_tests.rs` assert facts
  about this repository's own layout, so the split changed their answers rather
  than breaking them. An unnamed scan now resolves to two members, the root now
  declares `[workspace.dependencies]`, and the workspace root is now one
  directory above the crate. All three were renamed to say what they check, and
  the first two now assert member and dependency *names* rather than a count --
  a count of two would still pass if the wrong two came back.
- CI checks formatting instead of applying it (`cargo fmt --check` when `CI` is
  set), so drift fails the build rather than being silently rewritten where
  nobody is there to review it. A local `just stage1` still formats in place.
- Eight ADRs cited `run_stage_2.ps1` in their enforcement sections. The
  invariants still hold, so the mechanism reference moved to `just stage2`
  rather than the decisions being rewritten.

### Removed
- `scripts/run_stage_1.ps1` and `scripts/run_stage_2.ps1`. A Windows-only gate
  is not a gate contributors on Linux or macOS can run.

## [0.11.1] - 2026-08-23

### Fixed

- **`use std::io::{self, Write};` now counts as importing `io`.** A `self` in a
  use group puts the parent module in scope, not a name spelled `self`, and the
  use-tree reader took it literally. `io::Error` and `io::Result` were then
  reported as unimported paths -- which is the one-imported-segment shape the
  rule exists to encourage, so the tool was arguing against itself.

  A false positive introduced by `0.11.0`: only type position reaches this,
  because a `self` import is almost always a module used in type position
  rather than called.

  Found by upgrading a consumer. Four of that repository's remaining offences
  were this and nothing else.

## [0.11.0] - 2026-08-23

### Changed

- **`imported-paths` now checks type and trait position, not only calls.** This
  will report code that passed under `0.10.x`, so it is a minor bump rather
  than a patch.

  The rule only ever looked at call expressions. Its own rationale never was
  scoped that way -- "a file's `use` statements are its list of dependencies; a
  path written inline is a dependency that never reaches that list" is exactly
  as true of `impl std::fmt::Display for Widget`, which leaves a reader
  scanning the imports with no idea the file implements `Display`.

  Reported now: `-> std::io::Result<()>`, `fn f(p: std::path::PathBuf)`,
  `Option<std::path::PathBuf>`, `impl std::fmt::Display for Widget`.

  Still accepted, unchanged: `use std::io;` followed by `io::Result`, an
  imported type used bare, an uppercase-initial qualifier such as
  `<Vec<u8> as Iterator>::Item`, and paths inside `use` statements themselves.

  The omission was found from outside the tool. A repository in the same family
  sat at twenty-one inline qualified paths with a completely green gate,
  because every one of them was a type or a trait rather than a call.

  **Expect offences on upgrade.** Measured across six sibling repositories at
  the time of release: 6, 7, 10, 14, 86 and 99. The corrections the rule emits
  are the fix, and `--fix` does not apply them -- adding an import is not one of
  the corrections `--fix` is allowed to make.

  This tool corrected fifteen of its own in the same commit.

## [0.10.5] - 2026-08-22

### Fixed

- **A manifest finding is stated once, not once per workspace member.** This is
  a regression introduced in `0.10.2` and it inflated rather than hid, which is
  why it survived three releases.

  `workspace-dependencies` reads every manifest in the workspace, and
  `check_workspace` runs once per package, so the whole workspace's declarations
  were handed to all of them. `0.10.2` moved deduplication inside the
  per-package loop -- correctly, so that two members' `src/lib.rs` stop
  collapsing into one -- and that removed the only thing suppressing these.

  Found in `etheram-ibft-embassy`: **20 real findings reported as 580**, exactly
  29 copies of each, which is its member count. Nothing in the report said so;
  every copy was identical, so the number simply tracked how many members the
  workspace had.

  Each package is now handed only the declarations stated in its own manifest.
  Filtering rather than deduplicating, because a finding about
  `alpha/Cargo.toml` belongs to `alpha` and the loop walking the packages
  already knows which one it is in -- deduplication would have to infer it.

  The union is unchanged: all 20 distinct findings survive, across 12 files.
  Verified against the four other gated repositories, none of which lost a
  finding.

## [0.10.4] - 2026-08-22

### Fixed

- **Imports are ordered by their path, not by the line they are written on.**
  The comparison used the raw text, which misleads twice.

  It ends in `;` (0x3B), and that loses to any digit or letter -- so one path
  being a prefix of another at the final segment inverted the pair, and
  `aaa::select` read as belonging *after* `aaa::select4`.

  It may also open with `pub `, whose `p` beats the `u` of `use` -- so every
  re-export read as belonging above every plain import, whatever it named.

  Found in `etheram-raft-embassy` on `select` beside `select4`, `Either` beside
  `Either4`, and a `pub use` among ordinary imports. `cargo fmt --check` was
  clean on all of them, which makes this the same deadlock the case stand-downs
  exist to prevent, reached through the comparison instead: the rule demanded an
  order the formatter would immediately undo, so the corrections could not be
  applied at all.

  `ImportPath::is_ordered` now compares parsed segments, which is what rustfmt
  compares. The extension stand-down above it is left alone -- segment order and
  rustfmt agree there now, so it is belt and braces rather than load-bearing.

## [0.10.3] - 2026-08-21

### Fixed

- **An attributed import is ordered by its path, not by its `#[cfg(...)]`.** An
  item's span begins at its first attribute, so reading the line the span starts
  on handed a gated import its attribute as the thing to sort -- and as the text
  the offence quoted.

  The corrections this produced were wrong rather than merely noisy.
  `embassy-logging` gates four imports on three features, and following every
  one would have ordered them by feature name: `rtt_sink` above `qemu_sink`
  above `host_sink`, the import paths in reverse, by the rule that exists to
  alphabetise them. It cut the other way too -- two imports genuinely out of
  order went unreported because their attributes happened to sort.

  Every `ordered-imports` offence in `etheram-embassy` was this, all seven.

  `follows` deliberately still uses the item span: an attributed import sitting
  directly beneath another is consecutive, and anchoring that on the `use` line
  as well would put the attribute in the gap and stop the pair being compared.

## [0.10.2] - 2026-08-21

### Fixed

- **A workspace run no longer throws away offences from different members that
  happen to share a path.** Offences were deduplicated by content across the
  whole run. A path is relative to its package, so `src/lib.rs` in one member
  and `src/lib.rs` in another are two real files rendered as one string, and the
  second finding was discarded -- silently, with the summary, the omitted count
  and the exit code all counting the smaller number.

  Measured on `etheram-embassy`, whose 31 members repeat `src/lib.rs` and
  `tests/all_tests.rs` throughout: **390 offences reported as 364**, across four
  rules. `tests-layout` was the worst hit, reporting 4 of 12.

  Deduplication now happens per package, which is the widest scope in which two
  identical offences are certainly one finding. The case the original
  deduplication was written for still holds: the workspace question is asked
  once per package root, so a rule whose subject is the workspace can state the
  same finding twice while walking one member, and those still collapse.

  A checker that quietly reports less than it found is the failure this tool
  exists to refuse, and it was doing it to itself. The regression test builds a
  two-member workspace whose members carry identically named files.

## [0.10.1] - 2026-08-21

### Fixed

- **`not(test)` gates code OUT of the test build, and is no longer read as
  gating it in.** `test-free-source` counted a `test` identifier anywhere in a
  `cfg` predicate, so `#[cfg(all(not(test), target_arch = "arm"))]` -- which
  makes an item production-only -- was reported as test code living in the
  source tree. The rule said so in as many words, claiming `not(test)` gated on
  test "just as effectively".

  The predicate is now read with its polarity: a `not` applies to the group
  following it, that group is walked negated, and everything beside it keeps the
  polarity it inherited. Double negation lands back on gating.

  `any(test, ...)` is unchanged and still reported -- an item the tests can
  select is the thing this rule exists to find.

  Found in `etheram-embassy`, where `platform/common` guards its arm-only
  allocator this way: eleven offences, nine of them against code that cannot
  appear in a test build at all. The two that remain are a different shape --
  `not(all(not(test), target_arch = "arm"))` really is satisfied under `test`,
  and the fallback behind it returns a different answer to the tests than the
  shipped build gets, which is exactly what the rule is for.

## [0.10.0] - 2026-08-21

### Fixed

- **The primitives are types, not modules.** `u64::from_le_bytes` was reported
  as a path standing in for an import, with the correction
  `use u64::from_le_bytes;` — which does not compile, because a primitive's
  inherent function cannot be imported at all. An offence whose correction is
  not Rust is worse than a missed one.

  `imported-paths` tells a module from a type by case and has no type
  information, which is a documented trade. The primitives are the part of it
  that need not be guessed: their names are fixed by the language, so they are
  named outright — `u8` through `u128`, the signed and pointer-sized forms,
  `f32`, `f64`, `bool`, `char` and `str`. Matched whole, so a module called
  `u64_helpers` is still a module.

  Found in `etheram-ibft`, five offences no edit could clear.

- **Import ordering reads case as a shape rather than as a first letter.**
  `WAL_V2_MAGIC` beside `WalRecord` both open with a capital, so the case
  stand-down did not fire and the alphabet was demanded — while `cargo fmt`
  wanted the opposite order, and the two style editions want opposite orders
  from each other:

  |                                        | 2021            | 2024              |
  |----------------------------------------|-----------------|-------------------|
  | `WalRecord` against `WAL_V2_MAGIC`     | `WalRecord`     | `WAL_V2_MAGIC`    |
  | `Block` against `BLOCK_GAS_LIMIT`      | `Block`         | `BLOCK_GAS_LIMIT` |
  | `TinyEvmEngine` against `OPCODE_PUSH1` | `TinyEvmEngine` | `OPCODE_PUSH1`    |

  That is the same split already recorded for `Value` against `from_str`, so it
  gets the same answer: stand down, because declining to judge is correct under
  either edition while demanding an order is wrong under one of them.

  Found in `etheram-ibft`, where it cost sixteen offences no edit could clear
  and forced `ordered-imports` and `test-file-structure` to be stood down there
  to keep `cargo fmt --check` green.

  Shape is the initial and whether the segment is all capitals. Pairs sharing
  one are still judged — `ALPHA_TWO` against `ZETA_ONE`, `Alpha` against `Zeta`
  and `alpha` against `zeta` were each measured identical under 2021, 2024 and a
  plain sort.

### Added

- **`--rules` says what each rule wants, without a codebase to ask against.**
  A report names the rule that was broken; it does not say what the rule is
  for or what satisfying it looks like. `--rules` lists all twenty-one with a
  line of intent, a scrap of source that breaks the rule and the same scrap
  put right, then exits without scanning anything.

  Each rule answers for itself, the way it already answers `requirement`,
  rather than a table in the printer mapping name to prose -- a second idea of
  which rules exist would fall out of date the first time a rule changed its
  mind without the table being told.

  It honours `--format`, so the same listing is available as JSON. Both forms
  come from one type reading one list, which is what keeps them from drifting.

  Every rule the registry can hold is listed, including the two that stay out
  of an ordinary run until something configures them: `header` until it is
  told what the header says, and `spdx-matches-manifest` until a manifest
  declares a licence. Both are handed a stand-in that nothing reads, because a
  listing missing a rule reads as a tool that does not have it.

- **`--format json` carries a roster per package**, under a new `packages` key,
  each with `rules_applied`, `rules_skipped` and `rules_unconfigured` — the last
  as `{rule, requirement}` pairs, so a machine can tell a rule nobody asked for
  from one that could not run. The run-level keys every gate script already
  reads are untouched.

  The text report gained per-package rosters in `0.9.5` and this did not, so for
  one afternoon a gate script reading JSON got a different picture from a
  developer reading the terminal — which is precisely what
  [ADR-MachineReadableReport](docs/ADRs/ADR-MachineReadableReport.md) says this
  printer must not do.

- **`Runner::run_reporting`** — the same run, handing back what it would have
  printed. Both per-package bugs left the run perfectly `Ok` while the report
  contradicted itself, so every test asserting on the outcome was blind to them.
  `run` prints what this builds, so a test reads the same words a reader does.

## [0.9.5] - 2026-08-21

### Fixed

- **A scoped run no longer contradicts itself.** `--package node` listed
  `paired-test-file` among the rules it applied and, three lines below, reported
  `rules_skipped=1` for the same rule — because the summary folded in every
  section's stand-downs, including sections for packages the run was not
  walking. It counts only the packages actually scanned now.

## [0.9.4] - 2026-08-21

### Fixed

- **`--package` no longer errors in a repository whose config has sections.**
  `0.9.3` checked each `[package.<name>]` section against the packages the run
  was *walking*, so scoping a run to one member made every section for the
  others look like a typo — and scoping a run to one member is an ordinary thing
  to do. Sections are checked against the workspace now. Only a name no member
  carries is an error.

## [0.9.3] - 2026-08-21

### Added

- **A `[package.<name>]` section per member, in one `stern4rust.toml` at the
  workspace root.** A workspace whose members want different rules says so in
  one file and is judged in one call, rather than a config beside every manifest
  and a call each.

  Precedence runs command line, package, root, default, and each level
  *replaces* the one below rather than adding to it -- the argument already made
  for the command line against the file, one level down.

  `baseline` and `offence-threshold` are not keys a section has: a baseline is a
  set of fingerprints for one run and the threshold is about how the report
  ends, so neither is a property of a package. The per-package struct simply
  lacks them, so `deny_unknown_fields` rejects them with the message it already
  gives a misspelled key.

  A section naming a package the run does not scan is an error, for the reason a
  misspelled `--rule` is: it reads as a rule set being applied, and a package
  quietly running every rule when its section said to skip one is the silence
  this tool refuses. `deny_unknown_fields` cannot catch it, because the section
  name is data rather than a key.

  Measured on `etheram-raft`: four files and four calls became one file and one
  call, over 250 files, and the trap they carried went with them --
  `--manifest-path node/Cargo.toml` without `--package` measured 243 files and
  read as though it had measured 127.

  See [ADR-PerPackageConfiguration](docs/ADRs/ADR-PerPackageConfiguration.md).

### Fixed

- **`spdx-matches-manifest` can now apply to a workspace.** It never has.
  `ManifestResolver::license` compared a set of distinct licence strings against
  a count of packages, and those are only ever the same length when there is one
  package -- so four members all declaring `Apache-2.0` read as none declaring
  it, and the rule stood down saying the licence was missing.

  The licence is now resolved per package inside the scan loop, along with the
  rule registry and the exclusion set. `package_roots` and `license` are
  replaced by `packages()`, which returns each package with its own.

  **This is a behaviour change.** Any repository scanning more than one package
  at once will see the rule move from *not applied* to *applied*, and offences
  may appear. They are real: the rule was never able to speak there.

  See [ADR-ManifestDataIsPerPackage](docs/ADRs/ADR-ManifestDataIsPerPackage.md).

### Changed

- **The report names which rules ran against which package.** A workspace whose
  members answer to different rule sets gets a block each; one whose members
  agree gets one roster, said once and without a package name, which is exactly
  what every run prints today. An ordinary single-package run is unchanged.

  The `summary:` line keeps its shape and keeps answering for the run as a
  whole, so it understates: `rules_skipped=1` where one package of four stood a
  rule down is true and coarse. The blocks above it carry the detail, and every
  gate script in this family goes on parsing the line below.

## [0.9.2] - 2026-08-21

### Fixed

- **`ordered-imports` and `test-file-structure` no longer demand an order
  rustfmt will not write, for a path that extends another.**

  `use alloc::vec;` beside `use alloc::vec::Vec;` was reported as out of order,
  and could not be fixed: rustfmt writes the shorter path first, the rule
  demanded the longer, and stage 1 runs the formatter. Each run undid the last.

  The stand-down that exists for exactly this reason was not firing. It looks
  for the first pair of segments that differ, and here there is no such pair --
  the difference is between a segment and nothing at all, which `zip` cannot
  see. Compared as written the shorter line ends in `;` (59) where the longer
  carries on with `::` (58), so a plain sort demands the longer path first
  whatever follows. Every extension disagreed, not only the uppercase ones.

  Measured against rustfmt at both style editions before choosing the fix,
  because they disagree with each other about the rest of this: 2021 sorts an
  uppercase-initial crate last and `from_str` ahead of `Value`, 2024 does the
  opposite of both. On an extended path they agree -- shorter first -- for
  uppercase, lowercase, brace groups, globs and groups broken across lines.

  A rename is not an extension. `use aaa::bbb as ccc;` is one segment rather
  than two, rustfmt puts it ahead of `use aaa::bbb;` at both editions, and the
  existing comparison already agrees -- so that pair still answers to the
  alphabet. Standing down there would have lost a check that works.

  Found by `etheram-raft`, where it accounted for ten of twenty-nine remaining
  offences and no edit could clear them.

### Changed

- **`ImportPath`'s note on rustfmt's case handling was wrong for every
  edition.** It described 2021's rule for an uppercase crate and 2024's for an
  uppercase segment, so it matched neither as a whole. It now states both and
  gives the real argument for standing down: the editions disagree, this crate
  cannot know which one the code under inspection compiles with, and declining
  to judge is the only answer correct under either.

## [0.9.1] - 2026-08-20

### Changed

- **`tested-public-api` no longer counts the methods a `pub trait` declares.**
  Two shapes remain: a free `pub fn`, and a `pub fn` in an inherent impl.

  The rule already excused a method *implementing* a trait, because it carries no
  visibility of its own and is reached through the trait rather than named.
  Counting *declarations* while excusing every implementation of them was
  incoherent -- a trait method can only be called through an implementor.

  `etheram-core` measured the cost. It is a trait-definition crate, and the rule
  reported **15 offences, every one a trait method**. Satisfying them meant eight
  fake implementors whose only purpose was to be asserted against: a test of the
  compiler, not of the code. Across the family the rule goes from 72 offences to
  34, and every one of the 38 dropped is a declaration.

## [0.9.0] - 2026-08-20

### Changed

- **Three breaking changes, each a consequence of a rule this tool enforces on
  itself.**

  `Rule` gained `requirement`, so an external implementor must answer it -- the
  trait has no default bodies, by `pure-traits`.

  `src/finding/` module paths moved into `model/` and `parsing/`, as
  `src/rules/` did in `0.8.0` and for the same reason: `directory-file-count`
  refused a twenty-first file in one directory. Under
  [ADR-LibrarySurfaceIsNotAnApi](docs/ADRs/ADR-LibrarySurfaceIsNotAnApi.md)
  these are not breaking at all, since the library is not a public API -- but
  the note stays, because a reader whose build stopped compiling deserves to
  know why.

  **Baseline fingerprints changed, which invalidates every existing baseline
  once.** A checked-in baseline reports its entries as stale on the first run
  after upgrading; `--write-baseline` rewrites it, and the report already says
  so.

### Changed

- **A rule that could not run now says what it was waiting for.**
  `Rule::requirement` returns what a rule needs, and the report prints it:
  `header (needs --header-file)`,
  `spdx-matches-manifest (needs a `license` field in Cargo.toml)`.

  This is a breaking change for anyone implementing `Rule` outside this crate --
  the trait has no default bodies, so every implementor answers. Nineteen of the
  twenty-one answer `None`.

  The text was hardcoded in the printer until 0.8.0, when a second rule could go
  unconfigured and it began telling readers to pass `--header-file` for a rule
  waiting on a manifest field. Replacing it with a bare `(not configured)` fixed
  the inaccuracy and **lost the correction**: it said what was wrong without
  saying what to do, which Guiding Principle 1 requires of every finding. This
  restores it from the rule rather than from a hardcoded string.

### Changed

- **`src/finding/` is grouped into `model/` and `parsing/`**, with
  `tests/finding/` mirroring. Breaking for anyone importing a finder from the
  library, in the same way `0.8.0` was for the rules. The directory stood at 20
  files and `directory-file-count` would not allow a twenty-first, so the tool's
  own rule decided the split again.

- **`ItemNaming` replaces three copies of the same code.**
  `TestFileParser::name`, `RegistryParser::label` and `UnitTestFinder::describe`
  each carried the same match over `syn::Item` and an identical `source_line`
  fallback -- `OPEN_POINTS.md` recorded it as "three copies drift" and asked for
  the extraction to be deliberate rather than incidental to a bug fix.

  Only the shared half moved. The kind words stay with each caller, because one
  says `inline module` where another says `module`, and every one of those
  strings sits inside an offence description that baselines are keyed on.
  Sharing them would have been a silent breaking change for every baseline in
  the family.

### Added

- **`ADR-LibrarySurfaceIsNotAnApi`** — the library is **not** a public API.
  Depend on the binary. Module paths, type names and signatures may move in any
  release, including a patch.

  This was Phase 6 of the roadmap from the first release, and two restructures
  made it urgent: `0.8.0` moved every rule's module path and the release after
  moved every finder's, both because `directory-file-count` refused a
  twenty-first file in one directory. The tool's own rule reshaped its own
  library surface twice while no policy said whether that was allowed.

  The decision follows from a standard already in force: `CLAUDE.md` forbids
  unit tests, so every test lives in `tests/` and can only reach what is `pub`.
  **The surface is an artefact of the testing standard, not an offer.** It is
  exactly as wide as the test suite needs.

  Stated in `src/lib.rs` so it appears at the top of the `docs.rs` page, and in
  `README.md` beside the install instructions. Nothing about the behaviour of
  the tool changes.

### Fixed

- **A baseline no longer forgives by description.** `OffenceFingerprint` keys on
  file + rule + **subject**, not file + rule + description.

  The description was standing in for the subject, from before `Offence` carried
  one. That made **rule descriptions a published interface with nothing saying
  so**: a rule whose sentence gained a word reported its offences as new across
  every repository that had baselined them, all at once, with a spike in the
  stale-entry count as the only signal. The subject survives a rewrite of the
  sentence around it.

  Only `header` emits an offence with no subject, and it reports once per file,
  so the file and the rule already tell those apart; the description remains the
  fallback there.

  **This invalidates existing baselines, once.** Every fingerprint changes, so a
  checked-in baseline will report its entries as stale on the first run after
  upgrading. `--write-baseline` rewrites it, and the report already says so. It
  is the failure the old key made inevitable, triggered deliberately and once so
  that it stops recurring.

- **`tests-layout` no longer goes silent on a registry it cannot parse.** It
  reported nothing at all, which is indistinguishable from a registry it had read
  and found clean -- the silence Guiding Principle 2 refuses. It now states that
  the registry was not checked, once, with the syntax error as the correction.
  One offence rather than one per sibling file, since treating an unparseable
  registry as declaring nothing is the page of wrong answers R009 rejected.

## [0.8.0] - 2026-08-20

### Changed

- **Breaking, for anyone importing a rule from the library.** `src/rules/` is
  grouped into `source/`, `layout/`, `testing/` and `manifest/`, so every rule's
  module path moved: `stern4rust::rules::header_rule::HeaderRule` is now
  `stern4rust::rules::source::header_rule::HeaderRule`. Nothing was renamed or
  removed and no behaviour changed — only the path. The cargo subcommand is
  unaffected.

  The move was forced rather than chosen: `src/rules/` and `tests/rules/` both
  stood at exactly 20 files, and `directory-file-count` would not allow a
  twenty-first rule. The tool's own rule decided the layout.

  **Whether these paths were ever promised is exactly what has never been
  decided** — Phase 6 of [ROADMAP.md](docs/ROADMAP.md) is about committing to a
  library surface, and until it lands the answer is that they are not.

- **`Config` gained `manifest_license` and `workspace_dependencies`**, which is
  breaking for anyone constructing it without `..Config::default()`. Both are
  filled by `Runner` from the manifest; the command line has nothing to say
  about either.

- **Three new rules join the default set**, so a repository green on `0.7.0` may
  not be on `0.8.0`. Measured across the family they add: `workspace-dependencies`
  27, `ordered-imports` 10, `spdx-matches-manifest` 1 offence and one
  unconfigured package. `--skip <name>` turns any of them off.

### Added

- **`workspace-dependencies`**, the twenty-first rule: a workspace declares its
  dependencies once, in the root, and every member takes them from there with
  `.workspace` notation.
  [R021](docs/ADRs/R021-ADR-WorkspaceDependenciesRule.md)

  **Three requirements, one check.** The root holding all the references, each
  member using `.workspace`, and members declaring nothing new are the same
  requirement: `cargo` refuses to build a `foo = { workspace = true }` the root
  does not declare, so only the middle one needs code. That is the fourth time
  this repository has found the shape -- R009 (`E0583`), R014 (`E0046`), R016,
  and now this.

  Read from the TOML rather than from `cargo metadata`, because the question is
  *how* a dependency was written and resolution erases exactly that. All three
  tables count; a member pinning its own `proptest` splits the workspace as
  surely as a runtime dependency does.

  Intra-workspace path dependencies are included, decided on evidence:
  `etheram-ibft`'s root already centralises `execution-types` and `evm` as path
  dependencies while `node = { path = "../node" }` is spelled out in four
  members. Exempting them would have hidden all six of its findings.

  **27 offences across three workspaces.** `crap4rust` (11) and `grip4rust` (10)
  have no `[workspace.dependencies]` section at all; `etheram-ibft` (6) has one
  and leaks only on path dependencies. `braintax4rust` centralises all 65 of its
  dependencies and `etheram-raft` all 27, so the convention is demonstrably
  workable at that size. The five repositories that are not workspaces are
  silent -- not `(not configured)`, since the rule has everything it needs and
  simply has no subject.

### Changed

- **`src/rules/` is grouped into subfolders** -- `source/`, `layout/`,
  `testing/` and `manifest/` -- with `tests/rules/` mirroring exactly. Both
  directories stood at exactly 20 files, so `directory-file-count` would not
  allow a twenty-first rule. The tool's own rule decided the layout, which is
  self-gating working as intended.

- **Offences are deduplicated by content.** The workspace question is asked once
  per package root, so a rule whose subject is the *workspace* rather than the
  package stated each finding once per member: `etheram-ibft` reported 36 where
  there are 6. `Vec::dedup` was not enough -- two findings about one manifest
  interleave once sorted, so consecutive-only removal missed every copy after
  the first pair.

- **`ordered-imports`**, the nineteenth rule: imports in `src/` run in
  alphabetic order, on the pairs where the alphabet is the authority.
  [R019](docs/ADRs/R019-ADR-OrderedImportsRule.md)

  `test-file-structure` has asked this of `tests/` since 0.2.0 and nothing asked
  it of the source tree -- which is where `imported-paths` routinely *adds*
  lines, with nothing saying where a new one lands.

  **Verified consistent with `cargo fmt` before it was written**, since that is
  the only way it could be wrong in a way no user could fix. A controlled
  experiment on default settings showed rustfmt is not alphabetical: it hoists
  `crate::` ahead of everything, then sorts the rest. A naive rule would demand
  `aaa_crate` above `crate::` and `cargo fmt` would put it back -- the
  unsatisfiable file this repository hit once before. The rule reuses
  `ImportPath`, the same seam `test-file-structure` uses, rather than deciding
  again.

  The 10 findings were confirmed to survive formatting three ways:
  `cargo fmt --check` clean, standalone `rustfmt --check` clean, and the block
  extracted into a scratch crate came back byte-identical.

  **10 offences, all in `etheram-ibft`** -- 5 `node`, 4 `node-infra`, 1 `evm`.
  ROADMAP predicted "a wave of offences"; it is not one, and that entry was
  corrected. Recorded as the cost: **56% of adjacent import pairs in `src/` stand
  down**, because a source file leads with a `crate::` block where a test file
  never does. More than half of what the rule appears to check, it does not.

- **`spdx-matches-manifest`**, the twentieth: every file's
  `SPDX-License-Identifier` says what the manifest's `license` says.
  [R020](docs/ADRs/R020-ADR-SpdxMatchesManifestRule.md)

  `header` compares a header against a text file and nothing else and says so in
  its own "does not catch". A package states its licence twice -- manifest and
  every header -- and nothing held the two together.

  The expected value comes from **the package being judged** rather than a flag,
  which is the difference that matters: it needs no `--header-file`. That is how
  it found `braintax4rust/core/src/traits/mod.rs`, a three-line registry with no
  header at all -- `header` cannot catch it there, because `braintax4rust` has no
  header file to configure `header` with.

  A manifest naming no `license` leaves the rule **unconfigured** rather than
  offended, and the report names it. That was measured: reporting the silent
  manifest as an offence fired once per package root, and `braintax4rust` -- a
  workspace of twenty packages -- produced twenty identical `Cargo.toml` lines.
  `is_configured` is the mechanism this codebase already had.

  `etheram-core` is the other shape: no `license` field, no SPDX anywhere, and
  25 files asserting Apache-2.0 in prose that nothing machine-readable confirms.

  This is the first rule configured from the manifest, so `Config` gained
  `manifest_license`, `Runner` fills it once before building the registry, and
  `ManifestResolver` reads it.

### Changed

- **An unconfigured rule now reads `(not configured)`** rather than
  `(needs --header-file)`. Two rules can go unconfigured and the header rule is
  not what the other is waiting on; the old text was a hardcoded reason the
  registry's own doc warns against.

- **The rule set is complete at twenty**, the upper end of the range `CLAUDE.md`
  set. Phase 5 of the roadmap is closed, and a twenty-first rule is a decision to
  widen that range rather than to fill it.

## [0.7.0] - 2026-08-20

### Changed

- **Four new rules join the default set**, so a repository that was green on
  `0.6.0` may not be on `0.7.0`. Nothing was removed and no signature changed —
  the library surface is additive — but a linter gaining rules is a behaviour
  change for anyone gating on it, and it is called out here rather than left to
  be discovered. `--skip <name>` turns any of them off; a skipped rule is named
  as skipped in the report.

  Measured across the family, the four together add: `arrange-act-assert` 45,
  `paired-test-file` 34, and zero from `test-file-name-postfix` and
  `declared-by-name`.

### Added

- **`declared-by-name`**, the eighteenth rule: a module is declared by name, and
  `#[path = "..."]` on a `mod` is an offence.
  [R018](docs/ADRs/R018-ADR-DeclaredByNameRule.md)

  Not a rule about taste. `#[path]` is the one attribute that makes another rule
  here give a **confident wrong answer**: `registry-completeness` resolves a
  declaration to the file it names by convention, so a file reached through an
  explicit path is reported as **never compiled** when it compiles perfectly
  well. R009 accepted that gap on the grounds that the house standard forbids
  `#[path]` -- a convention `CLAUDE.md`, `OPEN_POINTS.md` and `RULES.md` all
  described and **no rule enforced**.

  Package-wide rather than registries-only. The standard names `all_tests.rs`
  because that is where the temptation is, but a `mod` in an ordinary source
  file is resolved by the same convention and misread the same way.

  `#[cfg_attr(unix, path = "...")]` is deliberately left alone: a platform-gated
  module is the one honest use, it cannot resolve by name on every platform
  anyway, and reporting it would accuse correct code.

  **Zero offences across ten repositories**, which confirms R009's assumption by
  measurement rather than assertion, and is the whole point -- the day it stops
  being true, the failure does not look like a `#[path]` attribute. It looks
  like `registry-completeness` accusing an innocent file, somewhere else
  entirely.

  Written as its own rule rather than folded into `module-registry` or
  `tests-layout`: those are scoped to one tree each, so the check would have
  been written twice, and their offence sentence -- "does not belong in a module
  registry, which holds ... `pub mod` declarations" -- would contradict itself,
  since `#[path = "x.rs"] pub mod x;` **is** a `pub mod` declaration.

- **`arrange-act-assert`**, the seventeenth rule: a test reads `Arrange`, then
  one or more `Act`/`Assert` pairs, with a blank line separating the sections.
  [R017](docs/ADRs/R017-ADR-ArrangeActAssertRule.md)

  **The original motivating example for this whole tool, shipped seventeenth.**
  `ROADMAP.md` carried it as "the oldest unbuilt one" since the first release.

  Every marker expands into the phases it names, and the expansion must read
  `Arrange` then one or more `Act`, `Assert` pairs. The merged forms expand
  identically to the separate ones, so a single check covers every legal shape
  and still rejects an Act with no Assert, an Assert with no Act, a test with no
  markers, and an Arrange dropped rather than merged.

  **`// Arrange & Act & Assert` is now part of the standard.** It was not in
  `CLAUDE.md`, and practice had outrun the standard: nine tests use it across
  the family, including this crate's own `tests/finding/section_tests.rs`. A
  rule written strictly to the standard as it stood would have failed its own
  repository on the first run.

  **The hard part was never the grammar.** The markers are comments, and `syn`
  discards comments, so the rule reads lines -- and a line scanner cannot tell
  code from a string containing code. This repository's tests are built from
  Rust source embedded in raw strings: a naive scanner reports **seven offences
  here that are every one of them a string literal**, plus ~156 across the
  family where a `}` at column zero inside a raw string ended a test early. The
  lines every literal occupies are taken from the token stream and skipped --
  comments are not tokens and literals are. Walking tokens rather than the
  syntax tree also reaches inside macros.

  Markers may carry trailing prose after `--`, `:` or `.`, all three observed in
  the family; a marker ends on a word boundary so `// Actually` is prose; and
  comment lines above a marker are folded into it, the same call
  `TestFileParser` already made.

  Measured across ~3,900 tests in nine repositories before the grammar was
  chosen: 68% canonical, 19% `Arrange & Act`, 6.6% `Act & Assert`, 9 fully
  merged, and **2 with multiple Act/Assert pairs**. Those two are why a stray or
  duplicated marker cannot be caught -- the permissiveness is recorded as the
  cost it is.

  **45 offences across the family** -- 23 `grip4rust`, 9 `braintax4rust`, 5
  `iceberg4rust`, 4 `crap4rust`, 3 `twin4rust`, 1 `etheram-core`, and **0 in
  `stern4rust`** over roughly 500 tests including the fixtures it had to learn
  to ignore.

- **`paired-test-file`**, the sixteenth rule: a `tests/a/b_tests.rs` names the
  source file it exercises, and `src/a/b.rs` exists.
  [R016](docs/ADRs/R016-ADR-PairedTestFileRule.md)

  The other side of the pairing from `twin4rust`, which starts at a source file
  and looks for its test. Nothing asked the reverse, and R015 recorded the gap
  in its own "does not catch". A test file outlives the module it was named for
  **silently**: it still compiles, still runs, still passes, and its name now
  points at nothing.

  Matched by path rather than by name alone, so a test file in the wrong
  directory is as unpaired as one whose source is gone.

  **Four findings in `etheram-ibft/node`, predicted by hand before the rule
  existed and reproduced exactly** -- 40 tests across four files named for
  source files that exist nowhere in the crate, all passing, in a crate whose
  gates are green. Across the family: 19 in `braintax4rust` (18 of them fixture
  crates), 8 in `grip4rust`, 2 in `crap4rust`, 1 in `slotgate`, and zero in
  `stern4rust`, `twin4rust`, `iceberg4rust` and `etheram-core`.

  `grip4rust`'s eight are **the same eight files `registry-completeness` found
  never compiled**. Two rules, approaching from unrelated directions, landing on
  the same files.

  `_proptest_tests.rs` is exempt, and that was measured: before the exemption
  the rule found 7 unpaired files in `node`, 3 of which were property-test
  suites whose real counterparts exist. Excluding them removed exactly those 3.
  `all_tests.rs` is exempt as a registry that would otherwise resolve to
  `src/all.rs`.

  The correction says "rename it after the source file it exercises, or delete
  it if that file is gone" -- deliberately **not** "create the missing file",
  since every unpaired file measured tested something real under a drifted name.

  **It assumes the package is mirrored**, and says so. A harness crate --
  `src/` apparatus, `tests/` named after behaviours -- is not:
  `etheram-ibft/validation` reports 53 and `system-tests` 28, correctly and
  uselessly. `--skip paired-test-file` is the answer, using rule selection as
  shipped; no new configuration was added.

- **`test-file-name-postfix`**, the fifteenth rule: a file under `tests/`
  holding at least one test is named `<X>_tests.rs`.
  [R015](docs/ADRs/R015-ADR-TestFileNamePostfixRule.md)

  The mirrored pairing -- `src/foo.rs` answering to `tests/foo_tests.rs` -- is
  the most load-bearing convention in the family, and it was enforced from one
  side only. `twin4rust` starts at a source file and looks for its test, so a
  `tests/rules/widget.rs` holding twenty tests was invisible to everything:
  `tests-layout` cared only that a registry existed, `registry-completeness`
  only that the file was declared, `test-file-structure` only about the order
  inside it, `test-naming` only about the function names. All of them passed it,
  while `twin4rust` separately reported the source file as untested.

  One direction only. Holding a test obliges the name; a `_tests.rs` file
  holding none is a different failure with a different correction, and is left
  out on purpose -- the same split R009 and R014 made.

  Two exemptions, both load-bearing rather than softening. `src/` is exempt
  because a `#[test]` there is already `test-free-source`'s offence and this
  rule's correction would be **wrong**: renaming `src/foo.rs` to
  `src/foo_tests.rs` leaves the test where it does not belong. Registries are
  exempt because a `#[test]` in a `mod.rs` is already `tests-layout`'s, and
  `mod.rs` cannot be renamed at all.

  **Zero offences across the family**, and the ADR says so plainly rather than
  burying it. The convention is already kept everywhere. The one real instance
  found anywhere is `validation_support.rs` in a `crap4rust` fixture tree -- a
  support file that grew a test, which is exactly how this drift happens -- and
  it sits outside the published package, so no ordinary run walks it.

  Does not catch an **orphan**: `banana_tests.rs` with no `banana.rs` behind it
  passes, since `<X>` is never resolved against the source tree. That gap stays
  open on `twin4rust`'s blind side.

- **`R012-ADR-TestNamingRule` and `R013-ADR-TestedPublicApiRule`**, written
  after the fact. Both rules shipped in `0.6.0` with only changelog prose behind
  them, against the standing obligation that every rule carries an ADR saying
  what it does **not** catch.

  R012 records the retreat as the decision: three attempts to verify a test's
  leading name part was the method under test, each abandoned on measurement,
  and why counting underscores is the only version that is never wrong.

  R013 records that the rule under-reports on purpose, and that gathering call
  sites from macro token streams is load-bearing rather than a refinement --
  assertions live in `assert!`, which never becomes syntax, so skipping them
  would report the best-tested code in a codebase as untested.

  `docs/RULES.md` gains the two matching sections, and the ADR index gains rows
  for R008 through R013, which had been missing since those rules shipped.

## [0.6.0] - 2026-08-19

### Added

- **`test-naming`**, the twelfth rule: a test is named
  `<method>_<conditions>_<result>`. The name and nothing else.

  It reads a name and counts underscores, and that retreat is the point. Three
  earlier versions tried to verify the leading part was the method actually
  under test -- looking in the body, then through the test file's helpers
  transitively, then against the mirrored source file. All three were measured
  across 1559 tests in eight repositories and all three accused correct code:
  tests of derived operators (`a < b` calls no named function), tests of derived
  methods (`from_str` on a `#[derive(ValueEnum)]` enum is a `fn` nowhere), and
  names reachable only through whatever a wide setup helper happened to touch.
  592 offences became 5.

- **`tested-public-api`**, the thirteenth: every public entry point is called by
  at least one test. The question `test-naming` gave up on, asked from the other
  end -- starting from declared entry points needs no guess about intent, and
  sidesteps derives entirely, since `Default::default` is not a `pub fn`
  declaration and can never be reported.

  Counted: a free `pub fn`, a `pub fn` in an inherent impl, and every method of
  a `pub trait`. Matched on **name and arity**; types and parameter order are
  not checked and cannot be without type inference, so the rule under-reports
  rather than accusing tested code.

  84 offences across the family. In this crate it found the six printer builders
  shipped untested in 0.4.0 -- `with_fixed`, `with_baseline`, `with_config_file`
  on both printers -- and `signature`, a method written minutes earlier in the
  rule's own supporting type.

- **`pure-traits`**, the fourteenth: a trait declares, it does not implement. No
  method in a `trait` declaration in `src/` may have a default body.
  [R014](docs/ADRs/R014-ADR-PureTraitsRule.md)

  Only one direction needed code. That every implementor implements every method
  is `rustc`'s `E0046` and needs no rule -- the same split
  [R009](docs/ADRs/R009-ADR-RegistryCompletenessRule.md) made, where the
  missing-file direction was likewise already a compile error.

  Four offences across the family, and three of them were here. `Rule` carried
  defaults on `check`, `check_workspace` and `is_configured`, so no rule's file
  said which question it answered -- an absent `check` meant "this rule is about
  the tree" or "this rule is half-written", indistinguishably. `is_configured`
  defaulted to `true`, which made every rule in this tool configured because
  nobody said otherwise: the silent pass this tool exists to catch, in the tool
  itself. The fourth is `Collection::is_empty` in `etheram-core`.

  The other six repositories hold 21 trait methods between them and not one
  default body. The standard was already being kept everywhere except in the
  tool that was going to enforce it.

  Removing the three defaults cost **27 bodies**: an empty `check_workspace` for
  the nine per-file rules, an empty `check` for the five whose subject is the
  tree, and `is_configured` returning `true` for the thirteen needing no
  configuration.

  Associated types and associated constants may still carry defaults -- neither
  is behaviour. Blanket impls are not caught, and are recorded as the rule's
  sharpest gap.

### Changed

- **Breaking, for anyone implementing `Rule` outside this crate.** `check`,
  `check_workspace` and `is_configured` no longer have default bodies, so an
  existing implementor stops compiling with `E0046` until it supplies all four
  methods. The fix is mechanical -- `Vec::new()` for whichever of the two check
  methods that rule does not answer, `true` for `is_configured` unless the rule
  needs configuration -- and the compiler names every one it is missing.

  This is the rule enforcing itself, and it is the shape of change the tool is
  meant to force: the trait now states what an implementor must decide instead
  of deciding it for them. Called out here rather than left to be discovered,
  the same way 0.2.0 called out an unreadable file moving from exit `1` to exit
  `2`. The library surface is still uncommitted (Phase 6 in
  [ROADMAP.md](docs/ROADMAP.md)); this is a pre-1.0 minor bump.

### Fixed

- **The summary line never carried `baselined=` or `fixed=`.** Both were
  documented in 0.4.0 and neither was implemented: the edits adding them failed
  silently against a `\` line continuation in the format string. Both are
  present now, after `offences`.

### Removed

- **`Args::parse_args`.** A thin wrapper over `parse_from(without_cargo_subcommand(env::args()))`
  that could not be tested without controlling the process argv, while both
  halves are public and tested. `main.rs` calls them directly.

## [0.5.0] - 2026-08-19

### Added

- **`directory-file-count`**, the tenth rule. A directory holds at most 20 `.rs`
  files, not counting its own index. `max-files-per-directory` in
  `stern4rust.toml` changes the limit -- this is the only rule whose number is a
  matter of taste rather than a fact about the code, and a rule pretending
  otherwise would be ignored rather than adjusted.

  20 rather than the 12-15 first considered: measured across eight repositories,
  12 puts all eight over the line. More to the point, a tighter limit fights the
  conventions this tool enforces elsewhere -- one struct per file, one
  implemented type per file, one test file per source file all manufacture files
  by design, and a limit punishing its own standards gets worked around.

  Registries do not count: a `mod.rs`, `lib.rs` or `all_tests.rs` is an index
  *of* the directory rather than something *in* it. `main.rs` does count, being
  an entry point holding real code.

  **Ten offences across five of eight repositories**, and the symmetry is exact:
  every repository over the line is over it on both sides -- 42/39, 30/37,
  28/28, 23/24, 23/22 -- because the mirrored-test-file convention means source
  and test directories grow together. Ten offences are five restructurings done
  twice.

  **It is the first rule that cannot be satisfied by editing a file**, and the
  first that `--fix` cannot help with: the correction is a `git mv`, a new
  `mod.rs`, a `pub mod` line in the parent, and a matching move under `tests/`.

- **`directory-subfolder-count`**, the eleventh. At most 5 subfolders per
  directory, checked at every level so sprawl cannot be pushed one directory
  down. `max-subfolders-per-directory` changes the limit.

  It is the counterweight: `directory-file-count` creates folders, and without
  this the cheapest way to satisfy it is a folder per file. **It finds nothing
  across the family today** -- the deepest tree is two levels and no directory
  has more than one subfolder -- and its ADR says so plainly rather than burying
  it. It is kept because `PackageTree` already models what it needs and because
  the folders it counts are about to be created.

  Two rules rather than one with two thresholds, so that a repository can adopt
  the file cap without the folder cap: `--rule` and `--skip` work by name, and
  here it matters, since one half has ten offences and the other has none.

### Changed

- **This crate's own `src/` and `tests/` were restructured** to satisfy
  `directory-file-count`, keeping the pattern that every rule so far has been
  satisfied by the repository that wrote it rather than baselined by it. `src/`
  now holds 8 files and 5 subfolders -- `finding/`, `reporting/`, `rules/`,
  `settings/`, `adoption/` -- and `tests/` mirrors it file for file. 33 moves on
  each side, eight new registries, and every `use` path rewritten.

  `settings/` rather than `config/`, because the folder holds `config.rs` and
  `crate::config::config::Config` is a path nobody should have to read. Five
  subfolders is exactly `directory-subfolder-count`'s limit, which is fair
  warning that the two rules together leave less room than they appear to.

  **This moves every public path in the library.** Anything importing
  `stern4rust::offence::Offence` now wants
  `stern4rust::reporting::offence::Offence`.


- **`stern4rust.toml` gained `max-files-per-directory` and
  `max-subfolders-per-directory`.** Both optional; the rules supply their own
  defaults. They are config-file-only rather than CLI flags, because a directory
  limit is a fact about a repository rather than a choice for one run.

### Fixed

- **`PackageTree` did not model a directory that held no files of its own.** A
  `src/` whose sources all live one level down was invisible to the walk, so a
  rule counting what a directory contains could never ask about it. Ancestors
  are now keys too, including the package root.

## [0.4.0] - 2026-08-19

### Added

- **`--fix`.** Repairs `test-file-structure` offences -- item order within a
  section, section order and blank lines -- then reports everything it could not
  repair, unchanged. The checks run against the repaired tree, so the report
  after `--fix` is the truth after fixing rather than before, and `fixed=N`
  joins the summary.

  It exists because doing this by hand four times in one day produced three
  separate string-handling bugs. A rewriter working from `syn` spans cannot make
  them: it moves whole line ranges without reading them, so a string literal
  containing something that looks like Rust travels like any other line.

  Three constraints, each of which the first version violated and each now
  pinned by a test:

  - **It never edits a file no rule governs.** The first version rewrote thirty
    `src/` files, merging their grouped imports into one alphabetical block --
    a convention no rule checks, so no rule would have restored it, and the run
    went green over a tree nobody had reviewed.
  - **It never writes an order `cargo fmt` will undo.** The second version
    sorted imports and put `use serde_json::Value` above
    `use serde_json::from_str`, which is precisely the pair
    `test-file-structure` stands down on. Imports are now moved as a block and
    never reordered.
  - **It never loses content.** The preamble and any trailing comment are kept.

  Both bugs were found by running it and reading the diff, not by the suite,
  which was green for both -- nothing tested the blast radius. See
  `docs/ADRs/ADR-FixOnlyWhatIsSafe.md`.

- **Baselines.** `--write-baseline` records the current offences and exits
  clean; later runs judge against the recorded set and fail only on what is new.
  `--baseline <PATH>` names one explicitly, `stern4rust-baseline.json` beside
  the manifest is discovered when nobody does, and `stern4rust.toml` can carry
  the path.

  `--rule` already let a codebase enforce one rule at a time. What it could not
  express is every rule against *new* code while tolerating what is already
  there -- which for a codebase with hundreds of existing offences is the
  difference between a gate that fails forever and no gate at all.

  **Keyed on file + rule + description, never the line.** An offence that moved
  because somebody added an import above it is the same offence; a baseline
  keyed on the line would go stale on the first unrelated edit, which is exactly
  when it is most needed. Counts are recorded rather than a set, so fixing one
  of two identical offences and introducing another still passes, while
  introducing a third does not.

  **Nothing is hidden quietly.** Every run that used a baseline names it and
  states how many offences it suppressed, `baselined=N` joins the summary, and
  an entry matching nothing is reported as stale so the file can be refreshed
  rather than trusted. A baseline that was asked for and is missing is an error,
  not an empty one.

- **`stern4rust.toml`**, beside the manifest it configures, holding
  `header-file`, `offence-threshold`, `rules`, `skip` and `exclude`. Every
  switch had to be repeated at every invocation, which is tolerable for a person
  running the tool once and useless for a repository wanting the same run in a
  gate script, a pre-commit hook and a developer's terminal.

  **The command line wins, per setting**, so one override does not mean
  restating the rest. For the list settings that is replacement rather than
  merging: `--rule header` meaning "header plus whatever the file selected"
  would be the opposite of what naming one rule means everywhere else.

  An unknown key is an error rather than a silently ignored line -- a misspelled
  `exclude` doing nothing would look exactly like one that worked -- and so is a
  file that exists and cannot be parsed. A missing file is the ordinary case and
  is not an error. `header-file` resolves relative to the config file, so a
  checkout works in any directory.

  **The report names the config it used**, and the JSON carries `config_file`,
  because a run configured by a file the reader never typed would otherwise have
  invisible switches in force.

- **`registry-completeness`**, the ninth rule. A registry declares every module
  beside it -- each sibling `.rs` file and each subfolder that has a registry of
  its own -- so nothing in the tree goes uncompiled. This closes the half of the
  registry question `tests-layout` and `module-registry` both leave open: they
  check that a registry exists and holds only declarations, not that the
  declarations are complete.

  **Only one direction needed a rule, and that was measured rather than
  assumed.** `pub mod missing;` with no `missing.rs` is a compile error --
  rustc reports `E0583` immediately. An orphan `.rs` file that no registry
  declares produces no error and no warning at all. Silence is the whole
  failure, so silence is all the rule looks for; the other half of the work
  proposed in `OPEN_POINTS.md` turned out to be the compiler's.

  `pub` is not required, since a private `mod name;` compiles the file just as
  well. An inline `mod name { ... }` declares no file and does not count.
  `main.rs` counts as a registry beside `lib.rs`, so a file declared only from
  the entry point is not reported as an orphan. The offence lands on the
  registry rather than the orphan, because the orphan needs no edit.

  On its first run across eight repositories it found **8 offences in one**:
  `grip4rust` has eight `*_analysis_tests.rs` files that `tests/all_tests.rs`
  declares none of -- roughly thirty tests in a published tool that have never
  once executed. Verified independently of the tool before it was believed.

- **`--exclude <GLOB>`**, repeatable, matched against the package-relative path,
  for the tree a repository cannot move -- vendored source, generated output.
  Separators are normalised, so a pattern checked in on one platform works on
  every other.

  **It is not a silent skip.** Every pattern is named in the report with the
  number of files it removed, `files_excluded=N` joins the summary line, and the
  JSON carries an `exclusions` array. A pattern that matched **nothing** is
  called out by name -- that is the case a bare total would hide, since an
  exclusion naming a tree that has moved or been deleted goes on looking like it
  is doing work.

  Exclusion happens after the walk rather than by pruning it: a tree that is
  never entered cannot be counted, and the count is the point. An uncompilable
  pattern is an error rather than a switch that quietly matches nothing.

  This is deliberately the opposite of the nested-package skip removed in
  `0.4.0`, which hid 27 files with no line accounting for them. See
  `docs/ADRs/ADR-ExclusionsAreCounted.md`.

- **`imported-paths`**, the eighth rule, and the first that applies to test
  files as well as productive ones. A function is called through a name the file
  imported, not through a path: `syn::parse_file(...)` compiles with nothing in
  the file mentioning `syn`, so a reader scanning the imports to see what this
  file needs is given a wrong answer.

  One imported segment stays legal and is the shape of the rule rather than an
  exception to it -- `use std::fs;` followed by `fs::read_to_string(...)` names
  the route once and still says at the call site which module the function came
  from. Type qualifiers (`Widget::new()`, `Self::inner()`) are left alone, told
  apart from modules by case, since the tool has no type information. Macros are
  not checked.

  The correction names the import to add and what the call then reads as, and
  the two path shapes split differently: `syn::parse_file` becomes
  `use syn::parse_file;` and `parse_file(...)`, while `std::env::args` becomes
  `use std::env;` and `env::args(...)`, keeping the qualifier that says
  something.

  It found 15 offences in this tool's own source on registration, five of them
  `syn::parse_file` -- one inside the finder implementing the rule.
  `etheram-core`, where the standard was written down, is at 0.
- **`single-implemented-type`**, the seventh rule. A source file outside
  `tests/` holds at most one type that carries behaviour: at most one struct or
  enum both declared in the file and given at least one impl block there.
  Structs and enums without impl blocks are unlimited, because plain data is not
  a subject and a file's payload types belong beside the subject that uses them.

  Both halves of that conjunction do work. *Declared here* means an
  `impl Display for SomeoneElsesType` does not make this file that type's home.
  *At least one impl block* counts trait impls as well as inherent ones, since
  both are behaviour -- `#[derive(...)]` is not an impl block in the syntax tree
  and correctly does not count.

  Measured across eight repositories before it was written, exactly one file
  broke it: this tool's own `src/report_printer.rs`, holding `ReportPrinter` and
  `ColumnWidths`. `ColumnWidths` now lives in `column_widths.rs` with three
  tests it never had while it was a private struct in another type's file.
- **`module-registry`**, the sixth rule. A `lib.rs` or `mod.rs` outside `tests/`
  is an index: it holds the header, the crate's inner attributes,
  `extern crate alloc;` and `pub mod` declarations, and nothing else.

  Inner attributes need no exception, because `syn` keeps `#![no_std]` on the
  file rather than among its items -- so a no_std crate root passes without the
  rule maintaining a list of attribute names. `extern crate alloc;` is the one
  non-`mod` item allowed, since a no_std crate has to say it somewhere and the
  crate root is where it belongs. `pub` is required, because a private `mod`
  hides part of the crate's shape from the file whose job is to state it.

  The sharpest thing it catches is the re-export shim -- `pub use` in a registry
  -- which these standards forbid outright and which forms in exactly this file.
  Measured across seven repositories it finds 24 offences in two: 17 `pub use`
  lines in `slotgate`, and 5 imports plus two entry-point functions in
  `crap4rust`'s crate root.

  `tests/` is left to `tests-layout`, which asks a different question of the
  same filenames and gives a different answer about a private `mod`. That
  disagreement is why `RegistryPolicy` is a type rather than a boolean threaded
  through a call site.

### Changed

- **`--offence-threshold` is no longer defaulted by clap.** It had to become
  optional internally so that "not passed" is distinguishable from "passed the
  default" -- without that, `stern4rust.toml` could never set the threshold,
  since every run would look like the reader had asked for 100. The default is
  unchanged at 100 and is applied after the config file is merged.
- **The summary line gained `fixed=N`** as well, after `baselined`.
- **The summary line gained `baselined=N`** as well, after `offences`. Always
  present, including as `baselined=0`.
- **The summary line gained `files_excluded=N`**, between `files_scanned` and
  `offences`, always present including as `files_excluded=0`. A gate script
  matching on the summary text will need updating.
- **The walker no longer skips a directory holding its own `Cargo.toml`.** That
  skip shipped in `0.2.0` and was silence: a run reported `files_scanned=67`
  where the tree held 94 `.rs` files, with no line accounting for the other 27.
  It also hid real files -- ~40 of the offences written off as `grip4rust`
  "fixture noise" were that repository's own integration tests, which merely
  lived under `tests/fixtures/`.

  Sample code a tool analyses is input, and input does not belong inside the
  package that ships. The fix is layout, not a skip; where a tree genuinely
  cannot move, an explicit exclusion the reader can see in the report is the
  answer. See `docs/ADRs/ADR-WalkEveryFileInThePackage.md`.

  **This raises counts for any repository keeping analysis input inside its
  published package.** `crap4rust` goes from 130 offences to 161.

### Fixed

- **`RuleRegistry` kept the rule set in two hand-maintained lists.** `from_config`
  built one and `known_names` built another, so a rule added to only one of them
  was applied by a default run while `--rule <name>` rejected it as unknown --
  which is exactly what `imported-paths` did on registration. There is now a
  single `all()` list that `from_config` narrows and `known_names` reads.

  The registry no longer names any rule in particular either: whether a rule has
  what it needs is asked through a new `Rule::is_configured`, defaulting to true
  and answered false by `HeaderRule` without a header. The `if` that knew about
  the header rule was how the second list started.
- **`ImplementedTypeFinder::walk` took two `&mut` accumulators**, against the
  house standard preferring return values. The two halves are now gathered by
  `declared()` and `implemented()`, each answering one question and returning
  it, which makes the recursion an expression rather than a side effect.

- **`test-file-structure` could demand an import order `cargo fmt` refuses to
  write.** The stand-down for orders that rustfmt rather than the alphabet
  decides was keyed on an import's *first* segment, so it missed a pair that
  shares its first segment and diverges later: `use serde_json::Value;` beside
  `use serde_json::from_str;` left a file that no edit could make green, because
  stage 1 runs the formatter first and it undid every fix. The decision is now
  made per pair, standing down where two paths first differ and the segments
  there are of different case.

  Measuring rustfmt to fix this turned up behaviour worth recording: it treats
  case as significant in *opposite* directions at the two levels. An
  uppercase-initial crate sorts behind every lowercase one (`Bbb::gamma` after
  `zzz::last`), while an uppercase-initial segment later in a path sorts ahead of
  its lowercase siblings (`serde_json::Value` before `serde_json::from_str`).
  `cargo fmt` and a standalone `rustfmt <file>` also disagree here; only
  `cargo fmt` matters, since that is what the gate runs.


- **A shared helper inside the tests tree made a file unsatisfiable.** Everything
  under `tests/` is one crate rooted at `all_tests.rs`, so a sibling reaches a
  helper through `use crate::support::...`. rustfmt sorts `self`, `super` and
  `crate` ahead of every other path -- and an uppercase-initial path behind them
  all -- so demanding the alphabet there put `cargo fmt` and
  `test-file-structure` in a loop neither could win, with stage 1 running the
  formatter first. The alphabetic check now stands down on any import pair
  involving such a path and still orders everything else.

### Documentation

- README documents all eight rules. `module-registry` and `single-implemented-type`
  had been added without a section, so the rule list stopped at five while the
  tool applied seven; the adoption example's offence counts were stale by two
  rules and are now measured against `braintax4rust`.

## [0.3.0]

Adoption, and the report finally saying what it did.

### Fixed

- **A run that did not apply every rule said it had.** Without `--header-file`
  the registry drops the header rule, and the report printed
  `All rules are satisfied` with `rules_skipped=0` — four rules of five applied,
  the fifth never named anywhere. That is the exact comfortable lie this tool
  exists to catch, told by this tool, and `README.md` compounded it by claiming
  the report said which rules ran. It did not. The bug predates the switches
  below; adding them is what made it visible.
- Four ADR links in `README.md` still pointed at the pre-`R`-prefix filenames
  and were broken. A link check now runs over every markdown file.

### Added

- **`--rule <NAME>` and `--skip <NAME>`**, both repeatable. Naming any rule with
  `--rule` makes the selection a whitelist; `--skip` subtracts from whatever is
  left. The default is unchanged: every rule, nothing excluded. Skipping wins
  over selecting, because between two readings of a contradictory instruction
  the one that checks less is the one that cannot quietly claim more.

  This exists for adoption. The survey against the six sibling tools found 717
  offences across 338 files and not one repository that could gate on this tool
  — `grip4rust` alone faces 233, which nobody switches on. `--rule header`
  narrows that same run to 6. A gate on one rule is a gate somebody turns on
  this afternoon.
- **Every report now names the rules it applied**, and names the ones it did not
  along with why. Three states rather than two: *applied*, *skipped* (a choice
  you made), and *unconfigured* (a flag you did not pass). Calling the third one
  skipped would blame you for a decision you never took; calling it nothing at
  all is what produced the bug above.

  ```text
  All applied rules are satisfied.

    applied: readable-source, test-file-structure, test-free-source, tests-layout
    not applied: header (needs --header-file)
  ```
- `rules_applied`, `rules_skipped` and `rules_unconfigured` in both the summary
  line and the JSON document.
- `RuleRegistry::known_names`, built by asking each rule its own name so the
  list the switches validate against cannot drift from the rules themselves.

### Changed

- **The text report's shape changed**, which matters if you parse it. The clean
  verdict is `All applied rules are satisfied` rather than
  `All rules are satisfied` whenever some rule did not run; an `applied:` line
  and, when relevant, a `not applied:` line precede the summary; and the summary
  gained `rules_applied=`, `rules_skipped=` and `rules_unconfigured=`. The
  existing summary prefix is unchanged, so a script matching
  `files_scanned=… offences=… rules_broken=…` still matches. The JSON gained
  keys only.
- An unknown rule name is an error (exit `1`), not a switch that quietly matches
  nothing. `--skip test-file-strucutre` that silently skipped nothing would look
  exactly like a switch that worked. The error lists the valid names.
- `--rule header` without `--header-file` is an error (exit `1`). The registry's
  habit of leaving an unconfigurable rule out silently is right for an omission
  and wrong for a request: asking for a rule by name and getting an empty run is
  worse than not asking.

## [0.2.0]

The release that makes the tool do something. `0.1.0` published a scaffold with
no rules; this one has five, two output formats, and a report built to be acted
on rather than only read.

### Changed

- **An unreadable source file now exits `2` instead of `1`.** This is a change
  to a published interface, not an addition. The line between the two codes is
  whether the work can still be enumerated: a bad manifest leaves no list of
  files to judge and stays a `1`, while one unreadable file among fifty leaves
  forty-nine worth reporting on and is a finding like any other. A wrapper that
  treats `1` as "investigate the tooling" will now see such a file as an
  ordinary offence. See `docs/ADRs/ADR-ExitCodeContract.md`.
- A directory holding its own `Cargo.toml` is no longer walked. It is a
  different package, and cargo would not compile its files as part of this one
  either. Measured against `crap4rust`: 94 files scanned down to 67, and its
  fourteen fixture crates stopped being judged as though they were its own code.
- Offences are sorted by file, then line, then rule before rendering. Rules run
  in registration order with the tree-wide pass last, so the report used to jump
  between files.

### Added

- **`readable-source`** — every `.rs` file can be read and parsed, and failing
  either is an offence rather than a reason to say nothing. Registered first,
  because its failure explains every other rule's silence about the same file.
  Written after a file on disk became 41 NUL bytes mid-development and the tool
  reported one fewer offence with no indication anything had been skipped.
- **`header`** — every `.rs` file opens with the repository's header, supplied
  by `--header-file` because it is never the same twice. Exact after
  normalisation, so a wrong year fails while a BOM, CRLF line endings and a
  trailing newline do not. One offence per file, carrying the whole expected
  header so the fix is one pass rather than a loop.
- **`test-file-structure`** — header, imports, constants, helpers, tests; each
  group alphabetical; spacing part of the shape. `Helpers` is defined by
  exclusion, so a kind of item nobody has thought of yet lands where a reader
  would put it.
- **`tests-layout`** — exactly one `tests/all_tests.rs` and a `mod.rs` in every
  subfolder on the way down, both holding only the header and `pub mod`
  declarations. The failure it exists for is silent by construction: a test that
  is never compiled cannot fail.
- **`test-free-source`** — no `#[test]`, `#[cfg(test)]` or
  `#[cfg_attr(test, ...)]` outside `tests/`. The line is `test` rather than
  conditional compilation: `#[cfg(feature = "...")]` and
  `#[cfg_attr(feature = "serde", derive(Serialize))]` are ordinary library work
  and are left alone, because a feature is selectable by the shipped build while
  `test` is the one predicate no shipped build ever sets.
- **A required `correction` on every offence** — what to do, not only what is
  wrong. Required rather than optional and enforced by `Offence::new`'s
  signature, so a new rule cannot be added without answering it. In the table it
  renders on its own indented line beneath the offence.
- **`--format json`** — the same run as a document with a stable shape, for a
  gate script or an agent. Nothing can parse the table reliably: paths and
  descriptions both contain spaces, and descriptions carry backticks, quotes and
  semicolons.
- `subject` and `expected` on an offence — the thing it is about, named, and the
  correct text where the rule knows it. The header rule puts the entire header
  in `expected`.
- **`--offence-threshold <N>`** — how many offences the report prints, default
  `100`, `0` for all. The cap is on what is shown and never on what is counted:
  the summary reports the true total, the omitted count is stated outright with
  the flag that raises it, and the exit code is decided from every offence, so
  capping to 1 against 200 offences still exits `2`.
- `Rule::check_workspace` beside `Rule::check`, both defaulting to reporting
  nothing. Some offences are about a tree rather than a file, and the file that
  carries such an offence is usually the one that does not exist.
- `docs/` — `ARCHITECTURE.md`, `RULES.md`, `IMPLEMENTED-FEATURES.md`,
  `OPEN_POINTS.md`, `ROADMAP.md`, and nine ADRs split into `R<NNN>-ADR-` for
  rules and unnumbered `ADR-` for everything else.

### Fixed

- A registry holding several strays produced that many byte-identical rows, all
  pointing at line 1, naming none of them. Each stray is now reported at its own
  line and by its own name — "the constant `LIMIT`", "the import
  `use std::fmt;`".
- An unreadable file no longer aborts the whole run, discarding every offence
  already found in every other file.

### Known limitations

See `docs/OPEN_POINTS.md`. The sharpest: a fixture tree with no `Cargo.toml` is
still walked and cannot be excluded — 101 of `grip4rust`'s 233 offences are this
and nothing else. Rules cannot be selected or disabled, and there is no
baseline, so adopting the tool on a large existing codebase is currently
all-or-nothing.

## [0.1.0]

### Added

- Publishable crate skeleton. Packages as `cargo-stern4rust` with a `stern4rust`
  library, so cargo resolves `cargo stern4rust`, matching `cargo-crap4rust`,
  `cargo-twin4rust` and `cargo-iceberg4rust`.
- `Args::without_cargo_subcommand`, the argv fixup every cargo subcommand needs:
  cargo runs `cargo stern4rust ...` as `cargo-stern4rust stern4rust ...`, so the
  name arrives twice, while running the binary directly does not repeat it. The
  strip is conditional and positional, so a package that happens to be named
  `stern4rust` survives.
- `--manifest-path` and `--package`, the two flags the whole family shares.
- Test harness: `autotests = false` with a single `[[test]] all_tests`, one test
  file per source file.

### Not implemented in this version

- The rules themselves. A run reported that nothing was implemented and exited
  `0`.
