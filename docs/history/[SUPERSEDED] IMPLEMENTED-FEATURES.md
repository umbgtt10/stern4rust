# Implemented Features

> **Superseded 2026-12-12.** A list of what each release built, which is the
> [CHANGELOG](../../CHANGELOG.md)'s job: it had stopped at 0.26.0. What is built
> today is in the per-tool rules documents, the README and the ADRs; the gaps
> are in [OPEN_POINTS.md](../OPEN_POINTS.md). Its links are as they were in
> `docs/`.

What `cargo-stern4rust`, `cargo-grout4rust` and `cargo-shuck4rust` do today.
Anything not listed here is not built, and
the known gaps in what *is* built are in [OPEN_POINTS.md](OPEN_POINTS.md).

## Project

- **Three tools on one engine** (0.28.0): `cargo-stern4rust` the shape and the
  style of a workspace (21 rules), `cargo-grout4rust` its design (12),
  `cargo-shuck4rust` its tests and their reach (7); `readable-source` in all
  three. Each reads its own `<tool>.toml` and discovers its own
  `<tool>-baseline.json`; `header-file` and the two directory limits are
  stern4rust's, `data-traits` grout4rust's, and a tool refuses a setting another
  reads. Behaviour unchanged: the union of the three reports is 0.27.1's over
  26 repositories. [ADR-ThreeToolsOneEngine](ADRs/ADR-ThreeToolsOneEngine.md)

- One test file per source file, each member's tests under `autotests = false`
  with a single `[[test]] all_tests`.
- Two gates: stage 1 (fmt, clippy `-D warnings`, tests) and
  stage 2 (the technology-free core, stern4rust against its own tree -- built
  from source rather than from whatever is installed --, `cargo-shear`,
  `dry4rust`, `crap4rust`, `twin4rust`, `iceberg4rust` and `cargo-deny`), every
  gate but the own rules taken from `serge4rust`.
- Self-gating: a rule that would fail this repository cannot be merged into it.
- An `R` ADR for every rule, and an unnumbered one for every load-bearing
  decision of the machinery.

## Version 0.26.0

### Rules

- `public-or-private` judges every item, not a method alone: a struct, enum,
  union, trait, alias, free function, static, module, import, foreign item or
  associated constant that is `pub(crate)`, `pub(super)`, `pub(self)` or
  `pub(in ...)`. A file's top-level constants, a struct's fields and the rest of
  `lib.rs` and `mod.rs` stay with the rules that judge them.
  [R025](ADRs/R025-ADR-PublicOrPrivateRule.md)

## Version 0.25.0

### Library surface

- `stern4rust-core` parses with syn 3 and `cargo-stern4rust` reads TOML with
  toml 1, so the command builds one syn and one winnow; the libraries take and
  return those versions' types, `DependencyTables::declared` toml 1's `Table`.
  Every rule reports as it did in 0.24.0.

## Version 0.24.0

### Rules

- `injected-dependencies` takes a type parameter bounded by a *value marker* for
  data, as it takes one bounded by the value traits: a value marker is a trait a
  member of the workspace declares with no items, its every supertrait a value
  trait or another value marker. `ValueMarkers` reads them from every member
  once, so one member's marker bounds another's parameters.
  [R038](ADRs/R038-ADR-InjectedDependenciesRule.md)

## Version 0.23.0

### Rules

- `tested-public-api` and `public-or-private` count a call's arguments inside a
  macro without its trailing comma, so `combine(first, second,)` is a call of
  two arguments. [R013](ADRs/R013-ADR-TestedPublicApiRule.md)
- `test-free-source`, `module-registry` and `tests-layout` name an attributed
  item they have no name for by its first line of code, not by its gate.
- What builds into the library leaves out every kind of item a `#[cfg(test)]`
  sits on, so the rules reading the package surface -- `record-home`,
  `records-and-objects`, `injected-dependencies`, `behaviour-tests` -- take no
  test-only item for library code; `owned-functions` reads a test gate as every
  other rule does.
- `injected-dependencies` follows a chain of locals eight deep, counting the
  locals alone. [R038](ADRs/R038-ADR-InjectedDependenciesRule.md)

## Version 0.22.0

### Rules

- **`imported-paths` judges patterns, other macros' bodies and macros' own
  paths.** The path a tuple-struct, struct or unit pattern carries is judged as
  a call's is; the body of a macro outside the standard family is read where it
  reads as code, `MacroBody` deciding, `quote!` and the compiler's built-ins
  never; and `std::vec![...]` or `serde_json::json!(...)` is reported with the
  import that replaces it. [R008](ADRs/R008-ADR-ImportedPathsRule.md)

## Version 0.21.0

### Rules

- **`imported-paths` reads the standard macros' arguments.** A call or a type
  reached through a path inside `assert!`, `assert_eq!`, `vec!`, `format!` or
  the rest of the family is reported at its own line, nested macros included;
  `StandardMacro` holds the family for this rule and `behaviour-tests` alike.
  Of `matches!`, what it matches and its guard are read, its pattern not.
  [R008](ADRs/R008-ADR-ImportedPathsRule.md)

## Version 0.20.1

### Rules

- `behaviour-tests` counts a call through a path to a trait method the package
  writes by hand as behaviour, as it counted the method called on a value.
  [R040](ADRs/R040-ADR-BehaviourTestsRule.md)
- A file reads every path a serde attribute spells as a string, so
  `record-home` no longer calls a mirror named only by `#[serde(with = "...")]`
  used nowhere. [R037](ADRs/R037-ADR-RecordHomeRule.md)

## Version 0.20.0

### Rules

- **`behaviour-tests`** -- a test under `tests/` that names a record of its
  package and calls nothing of it but records' accessors and derived traits is
  reported. `PackageSurface` sorts `src/` into records -- Records of
  `records-and-objects` writing no trait method by hand -- and behaviour;
  `TestSubjectFinder` and `TestBodyVisitor` follow a test's helpers, local
  methods and standard macros. On by default.
  [R040](ADRs/R040-ADR-BehaviourTestsRule.md)

## Version 0.19.0

### Structure

- **A technology-free core and a cli crate.** The rules are `stern4rust-core`
  (`core/`, library `stern4rust`): `#![no_std]`, depending on globset,
  proc-macro2, quote and syn alone, reaching the machine through five ports --
  `SourceTree`, `WorkspaceReader`, `ConfigSource`, `BaselineStore`,
  `ReportRenderer` -- and taking the command it runs as a `Tool`. Since 0.29.0
  each tool's rules are a crate of their own, as free of technology:
  `stern4rust-rules`, `grout4rust-rules`, `shuck4rust-rules`. The shell is
  `stern4rust-cli` (`cli/`, library `stern4rust_cli`), which implements them;
  each command (`tools/`) is a `main` handing it its tool. Paths in the core are
  `SourcePath`s, and a path that is not UTF-8 fails the run rather than being
  judged under a lossy name. [ADR-TechnologyFreeCore](ADRs/ADR-TechnologyFreeCore.md)

## Version 0.18.0

### Rules

- **`immutable-returns`** -- a function does not hand out a mutable reference:
  any function in `src/` whose return type is, or structurally contains, a
  mutable reference is reported, with `-> &mut Self` offered `self` by value.
  `&'static mut`, trait impl methods (reported at the author's own trait
  declaration) and returned callback contracts are left alone; `tests/` is
  exempt. Clean on this repository and on fifteen of the sixteen repositories in
  the family; two offences in the other. On by default.
  [R028](ADRs/R028-ADR-ImmutableReturnsRule.md)
- **`distinct-tuple-elements`** -- a tuple in a return type repeats no element
  type: any function in `src/`, private or public, whose return type holds a
  tuple with two elements of one type -- at the top, in a generic, behind a
  reference -- is reported once, with the correction to return a struct. Types
  compare as written, lifetimes ignored, aliases unresolved. Clean on this
  repository after two fixes here and on seven other repositories in the
  family; 81 offences across the other eight. On by default.
  [R029](ADRs/R029-ADR-DistinctTupleElementsRule.md)
- **`leading-constants`** -- a source file reads header, imports, constants,
  then everything else: a module-level `const` or `static` in `src/` declared
  after any item that is neither an import nor a constant is reported once per
  file, naming the item it follows. Imports and `mod` declarations are not
  judged, inline modules are not descended into, registries and `tests/` are
  exempt. Clean on this repository and on six others in the family; 134
  offences across the other nine, every one of them fixable. On by default.
  [R031](ADRs/R031-ADR-LeadingConstantsRule.md)
- **`implemented-in-one-file`** -- a type's inherent impl lives in one file: a
  type with inherent `impl` blocks in two or more files of its package is
  reported once, at its declaration, naming every file. Names declared in two
  files are alternatives, each implemented beside its own declaration; impls a
  `#[cfg]` selects, by their `mod` declaration, the file or the impl, are
  offered a trait per platform. Trait impls are left alone; `tests/` is exempt.
  Clean on this repository and on twelve others in the family; four types in
  three. On by default. [R026](ADRs/R026-ADR-ImplementedInOneFileRule.md)
- **`public-or-private`** -- a function in an inherent impl is `pub` or private:
  each `pub(crate)`, `pub(super)`, `pub(self)` or `pub(in ...)` method in `src/`
  is reported at its name, the correction read from the package's call sites --
  private where no other file calls it, `pub` with a test where one does, and
  `implemented-in-one-file` where the type's impl is spread. Trait impls are
  left alone; `tests/` is exempt. Clean on this repository and on four others in
  the family; 124 offences across the other eleven. On by default.
  [R025](ADRs/R025-ADR-PublicOrPrivateRule.md)
- **`ordered-impl-functions`** -- an inherent impl lists constructors, fewest
  parameters first, then `pub` functions, then the rest, each alphabetical,
  constants and types ahead: one offence per block out of order, naming the
  first member misplaced. Trait impls are left alone; `tests/` is exempt. Every
  repository in the family had blocks out of order -- 729 across sixteen, 53 of
  them this repository's, which `--fix` reordered -- and the fixer declines none.
  On by default. [R027](ADRs/R027-ADR-OrderedImplFunctionsRule.md)
- **`typed-errors`** -- a library's public functions fail with an error type of
  their own: a public function of the library target -- the files `src/lib.rs`
  reaches -- returning a `Result` that fails with a `String`, a `&str` or a
  boxed `dyn ...Error` is reported at its name, a `pub` trait's methods at the
  trait. A binary's files, trait impls and `tests/` are left alone; a harness
  or an `xtask` skips it by configuration. 250 offences across the sixteen
  repositories, five of them in every `xtask` the family shares, this
  repository's included, which take typed errors here. On by default.
  [R030](ADRs/R030-ADR-TypedErrorsRule.md)
- **`shared-constants`** -- a module-level constant is private, or public and
  shared from a constants file: a `pub const` in `src/` read by no other file,
  by one, or by two or more from beside a type or a function is reported, with
  the correction its case calls for, and restricted visibility on its own.
  Readers are counted by name across every member of the workspace, `tests/`
  included, from an index the runner builds once. Statics, associated constants,
  registries and `tests/` are left alone. 228 offences across the sixteen
  repositories; this repository has none. On by default.
  [R032](ADRs/R032-ADR-SharedConstantsRule.md)
- **`timeless-tests`** -- a test reads no clock and waits on no timer: in
  `tests/`, `benches/` and `src/`'s test modules, a function reading
  `Instant::now` or its kin, an `elapsed()` off one, sleeping, racing a
  `timeout` or drawing unseeded randomness is reported once, at its name, naming
  the first call. Calls are resolved through the file's imports, macro
  arguments are read, string literals are data, and Tokio's paused clock lets
  `tokio::time` through. 171 functions across the sixteen repositories, 127
  tests and 44 helpers -- the heuristic census's own, function for function;
  this repository has none. On by default.
  [R033](ADRs/R033-ADR-TimelessTestsRule.md)
- **`injected-time`** -- time reaches production code through a port: in the
  library target, a function reading a clock, waiting on a timer or racing one
  is reported once, at its name, naming the first call, unless it implements a
  port -- a trait the package or a dependency declares, not the standard
  library's. A binary's files, test code, randomness and a
  port's default bodies are left alone. A runtime workspace skips it at its root
  and a core takes it back with `[package.<name>] skip = []`, which now replaces
  the root's list rather than falling back to it. 168 functions across the
  sixteen repositories, every protocol-repository one in `system-tests`; this
  repository has none. On by default.
  [R034](ADRs/R034-ADR-InjectedTimeRule.md)
- **`records-and-objects`** -- every struct in `src/` is a record or an object,
  by its impl blocks across the package, read through one classifier in
  `finding/parsing/shapes/`: a record has no behaviour -- getters, plain
  constructors, `with_` steps and value-trait impls do not count -- so its
  fields are all `pub` and it has no accessors; an object's fields are all
  private. One offence per struct, at its name: getter-only, a record hiding a
  field, an object exposing one, a tuple struct's by position. Enum variants'
  fields, `tests/` and `#[cfg(test)]` code are left alone. Replaces
  `private-fields`, built on 2026-10-23 and never released. By the census of
  2026-10-24, 120 records with non-`pub` fields, 104 getter-only and 96 objects
  exposing fields across the family; this repository's 8 records -- `Config`,
  `RuleExplanation` and six more -- lost their 56 accessors with it. On by
  default. [R035](ADRs/R035-ADR-RecordsAndObjectsRule.md)
- **`record-home`** -- a record or a data enum, by `records-and-objects`'
  classifier, is `pub` in a file named after it when the crate's public API
  names it, nothing uses it, or two or more files -- or a test, or another
  crate -- do; private inside its only user otherwise. Users are the files of
  the workspace naming it, read through the same index as `shared-constants`,
  and the declaring file's own code; the public API is read by
  `PublicApiNames`. By the census of 2026-10-24, 31 records and 18 enums to
  move out to a file of their own and 19 records and 4 enums into their only
  consumer across the family; this repository's one of each moved with it --
  `MarkerPhase` out of `test_marker.rs`, `ScanTotals` into `runner.rs`. On by default.
  [R037](ADRs/R037-ADR-RecordHomeRule.md)
- **`injected-dependencies`** -- a field declared as a trait receives only what
  the caller passed in, judged in every constructor, `Default`, `From` and
  `TryFrom` impl, in what a constructor hands another constructor of its type,
  and in every `self.field = ...` elsewhere. The pieces are in
  `finding/parsing/dependencies/`: `SeamTypes` says which types are seams,
  `PassedIn` whether a value came from the caller, `DependencyFills` where a
  body fills its type's fields, and `BuiltText` names what was built. A
  builder, by the shared classifier, is left alone. By the census of
  2026-10-25, about 15 constructors across the family; this repository's two,
  `RuleRegistry::from_config` and `RewriterRegistry::all`, gave way to
  `RuleCatalog`, which composes the rules and fixers both registries take.
  On by default. [R038](ADRs/R038-ADR-InjectedDependenciesRule.md)
- **`constructor-injection`** -- a dependency enters a type through its
  constructor: no method, associated function, free function or trait-declared
  method takes one on each call. The pieces are in
  `finding/parsing/dependencies/`: `ParameterSeams` says which parameters are
  dependencies -- a seam, by `SeamTypes`, bounded by a trait other than a value
  trait or marker, a closure, a future, a conversion, an iteration, a byte or
  serialisation stream, a container or a configured data trait (`ValueMarkers`'
  `is_data`) --; `DependencyHolders`, read from the whole workspace like the
  value markers, which types hold one through their fields however deep, which
  records carry one by a field of their own, and whether one type holds
  another (`holds_type`); `HandedParameters` which parameters a body hands into
  what it builds, and into which types; and `ReturnedParts` what a function's
  return type composes. Constructors, builders, factories, trait
  implementations, `main` and tasks are left alone. By the rule's run of
  2026-12-07, 162 parameters in 14 of 26 repositories; this repository's one,
  `HeaderSource::read`, now reads through a `HeaderSource` built with its source
  tree. On by default.
  [R041](ADRs/R041-ADR-ConstructorInjectionRule.md)
- **`distinct-dev-dependencies`** -- a `[dev-dependencies]` entry repeating a
  `[dependencies]` entry of its manifest, written alike and adding nothing to
  it, is reported against the manifest. `DependencyTables` reads every table,
  `[target.<cfg>]` ones included, with each entry's version, features, default
  features and optional; `ManifestDependency::repeats` decides; every package is
  judged, workspace or not. By the census of 2026-10-26, four entries in three
  of ten repositories, this repository's `clap` removed first. On by default.
  [R039](ADRs/R039-ADR-DistinctDevDependenciesRule.md)
- `test-file-structure` names, sorts and quotes an attributed import by its
  `use` line rather than by the attribute its span opens on, read by
  `ItemNaming::import_line`, which `ordered-imports` now shares.
  [R002](ADRs/R002-ADR-TestFileStructureRule.md)
- `test-file-structure` compares imports on their parsed path, through
  `ImportPath::in_order`, the judgement `ordered-imports` makes: a trailing `;`
  and a leading `pub ` no longer decide a pair.
  [R002](ADRs/R002-ADR-TestFileStructureRule.md)
- Both import rules read an import's path as what follows its `use` keyword, so
  a restricted visibility -- `pub(crate) use` -- and an attribute sharing the
  line are ignored, as `pub` was. [R019](ADRs/R019-ADR-OrderedImportsRule.md)
- Both import rules stand down on a pair the style editions order apart, judged
  by `VersionSort`, the style guide's version sorting, against a byte compare:
  `item2` against `item10`, `a_b` against `aB`, `rad` against `r#ref`.
  [R019](ADRs/R019-ADR-OrderedImportsRule.md)

### Autofix

- `--fix` repairs `leading-constants` offences too, moving each misplaced
  constant with its attributes and attached comment to the end of the constants
  group, in packages that apply the rule. It declines a file with a
  `macro_rules!`, a constant or leader sharing a line with another item, and an
  opening comment running into the first item; those offences stay and say why.
- `--fix` repairs `ordered-impl-functions` offences: whole members moved with
  their attributes, doc comments and attached comment, only the lines between a
  block's braces changing. It declines a block with a macro among its items, two
  members on one line, or a comment standing free between two functions.
- Two fixers of one file compose: each runs on what the one before left.
- `--fix` reorders a test file only where the package applies
  `test-file-structure`: a package that skips it, or a run selecting other
  rules, has its test files left as they are.

## Version 0.17.0

### Rules

- **`owned-functions`** -- a file with a subject owns its functions: a source
  file that declares a type or a trait, or holds an impl block, holds no free
  function, nested ones included. Functions a framework or the language
  requires free and `main` in an entry file are left out; files of functions
  alone, `tests/`, `lib.rs`, `mod.rs` and `build.rs` are untouched. Clean on
  this repository; 170 offences across eleven other repositories in the family.
  On by default. [R024](ADRs/R024-ADR-OwnedFunctionsRule.md)

## Version 0.16.0

### Rules

- **`named-subject`** -- a source file is named after its subject: a type it
  implements, or with none, one of the traits and types it declares. The stem
  may be the type's name or its last whole words. Entry points, module roots,
  `tests/`, `benches/`, `examples/` and `src/bin/` are exempt. Clean on this
  repository; 57 offences across eight other repositories in the family. On by
  default. [R023](ADRs/R023-ADR-NamedSubjectRule.md)
- **`single-implemented-type`** finds a file's subject through the same reading
  of "named after", and its suggested file keeps an acronym in capitals as one
  word. [R007](ADRs/R007-ADR-SingleImplementedTypeRule.md)

## Version 0.15.0

### Rules

- **`single-implemented-type`** reports the companion rather than the subject.
  The subject is the implemented type the file is named after, wherever it
  stands in the file; with no type named for the file, the first. The count of
  offences is unchanged. [R007](ADRs/R007-ADR-SingleImplementedTypeRule.md)

## Version 0.14.0

### Rules

- **`returned-mutations`** -- a function returns its output; it does not write
  it through a `&mut` parameter. Any parameter in `src/` whose type is, or
  structurally contains, a mutable reference is reported against that
  parameter. `&mut self`, trait impl methods (reported once at the author's own
  trait declaration instead) and callback contracts are left alone; `tests/` is
  exempt. Clean on this repository and on `slotgate`; 43 offences across five
  other `*4rust` tools. On by default.
  [R022](ADRs/R022-ADR-ReturnedMutationsRule.md)

## Version 0.11.0

- `imported-paths` extended from call expressions to type and trait position.
  `-> std::io::Result<()>`, `fn f(p: std::path::PathBuf)`,
  `Option<std::path::PathBuf>` and `impl std::fmt::Display for Widget` are
  reported; `use std::io;` with `io::Result`, imported types, uppercase-initial
  qualifiers and `use` statements themselves are not.
- The rule body gained no new logic. The segment test `offending` already
  performed became `offending_path`, and `visit_type_path` and
  `visit_item_impl` call it. `impl X for Y` needs its own visit because syn
  carries the trait as a bare `Path` rather than a `Type`.
- Fifteen offences corrected in this tool's own sources and tests, using the
  corrections the rule emits.

## Version 0.10.5

### Reporting

- A manifest finding is stated once per run rather than once per workspace
  member. Each package is handed only the declarations from its own manifest.
  [ADR-ManifestDataIsPerPackage](ADRs/ADR-ManifestDataIsPerPackage.md)

## Version 0.10.4

### Rules

- `ordered-imports` compares parsed path segments rather than the line as
  written. The trailing `;` and a leading `pub ` were both corrupting the sort.
  [R019](ADRs/R019-ADR-OrderedImportsRule.md)

## Version 0.10.3

### Rules

- `ordered-imports` judges and quotes an attributed import by its path rather
  than by the `#[cfg(...)]` above it. An item's span starts at its first
  attribute, which had made the gate the sort key.
  [R019](ADRs/R019-ADR-OrderedImportsRule.md)

## Version 0.10.2

### Reporting

- A workspace run counts every member's offences. Deduplication is per package
  rather than per run, so two members sharing a package-relative path -- and in
  a large workspace they nearly all share `src/lib.rs` and `tests/all_tests.rs`
  -- no longer lose the second finding. Found in `etheram-embassy`: 390
  offences reported as 364, across four rules.

## Version 0.10.1

### Rules

- `test-free-source` reads a `cfg` predicate with its polarity. `not(test)`
  gates an item out of the test build, making it production-only, and is no
  longer reported as test code in the source tree. `any(test, ...)` is
  unchanged. [R005](ADRs/R005-ADR-TestFreeSourceRule.md)

## Version 0.10.0

### Discoverability

- **`--rules`** lists every rule with a line saying what it wants, a scrap of
  source that breaks it and the same scrap put right, then exits without
  scanning. All twenty-two, in registry order, so the listing reads in the same
  order as the roster a report prints. Honours `--format`, so the same listing
  is available as JSON. Nothing is walked, read or judged, so it works in a
  checkout with no manifest worth reading and always exits clean.
  [ADR-RulesExplainThemselves](ADRs/ADR-RulesExplainThemselves.md)
- Every rule the registry can hold is listed, including the two that stay out
  of an ordinary run until configured -- `header` and `spdx-matches-manifest`.
  A listing missing a rule reads as a tool that does not have it.
- `--manifest-path` and `--package` carry help text. They were the only two
  flags printing an empty description.

### Rules

- **`imported-paths` names the primitives instead of guessing at them.**
  `u64::from_le_bytes` was reported with the correction `use
  u64::from_le_bytes;`, which does not compile at all. `u8` through `u128`, the
  signed and pointer-sized forms, `f32`, `f64`, `bool`, `char` and `str`,
  matched whole. [R008](ADRs/R008-ADR-ImportedPathsRule.md)
- **`ordered-imports` reads case as a shape rather than as a first letter.**
  `WAL_V2_MAGIC` beside `WalRecord` both open with a capital and the two style
  editions order them oppositely, so the pair stands down like every other
  cross-case pair. [R019](ADRs/R019-ADR-OrderedImportsRule.md)

## Version 0.9.1

### Rules

- **`tested-public-api` counts two shapes, not three.** A free `pub fn` and a
  `pub fn` in an inherent impl. Neither half of a trait counts: an implementing
  method is reached through the trait rather than named, and a declared one has
  no behaviour behind it to test. Across the family, 72 offences to 34.

## Version 0.9.0

### Reporting

- A rule that could not run **says what it was waiting for**:
  `header (needs --header-file)`,
  `spdx-matches-manifest (needs a `license` field in Cargo.toml)`.
  `Rule::requirement` answers it, so the printer names no rule in particular.
- `tests-layout` reports a registry it cannot parse as **unchecked** rather than
  saying nothing. One offence, not one per sibling file.

### Baselines

- Keyed on file + rule + **subject**, not the description. A rule may reword an
  offence without every baseline in the family reporting it as new.

### Structure

- `src/finding/` is grouped into `model/` and `parsing/`, mirrored in `tests/`.
- `ItemNaming` holds the identifier an item declares and the source-line
  fallback, where three parsers each carried both.

### Library surface

- **Decided: the library is not a public API.** Depend on the binary. Everything
  is `pub` because this repository forbids unit tests, so the surface is as wide
  as the test suite needs and no wider a promise than that.
  [ADR-LibrarySurfaceIsNotAnApi](ADRs/ADR-LibrarySurfaceIsNotAnApi.md)

## Version 0.8.0

### Rules

- **`workspace-dependencies`** -- a workspace declares its dependencies once, in
  the root, and every member takes them with `.workspace`. The three
  requirements asked for are one check, because `cargo` refuses to build a
  `workspace = true` the root does not declare. Read from the TOML, since
  resolution erases how a dependency was written; all three dependency tables
  count; intra-workspace path dependencies are included. 27 offences across
  three workspaces, and silent on the five repositories that are not workspaces.
  [R021](ADRs/R021-ADR-WorkspaceDependenciesRule.md)

- **`ordered-imports`** -- imports in `src/` run in alphabetic order, reusing
  the `ImportPath` stand-down so the rule and `cargo fmt` cannot disagree.
  Verified against rustfmt by controlled experiment before it was written. 10
  offences, all in `etheram-ibft`. Records that 56% of `src/` import pairs stand
  down. [R019](ADRs/R019-ADR-OrderedImportsRule.md)
- **`spdx-matches-manifest`** -- every file's SPDX identifier says what the
  manifest's `license` says. The first rule configured from the package being
  judged rather than the command line, so it needs no `--header-file`; a
  manifest naming no licence leaves it unconfigured rather than offended.
  [R020](ADRs/R020-ADR-SpdxMatchesManifestRule.md)

### Structure

- `src/rules/` is grouped into `source/`, `layout/`, `testing/` and `manifest/`,
  with `tests/rules/` mirroring exactly. `directory-file-count` would not allow a
  twenty-first file in one directory, so the tool's own rule decided the layout.

### Reporting

- Offences are deduplicated by content, per package. The workspace question is
  asked once per package root, so a rule whose subject is the workspace rather
  than the package stated each finding once per member -- 36 where there were 6.
  Per package rather than per run because a path is relative to its package: two
  members' `src/lib.rs` are two files with one name, and collapsing across the
  run discarded the second.
- An unconfigured rule now reads `(not configured)` rather than
  `(needs --header-file)`. Two rules can go unconfigured, and the header rule is
  not what the other is waiting on.

## Version 0.7.0

### Rules

- **`declared-by-name`** -- a module is declared by name; `#[path = "..."]` on a
  `mod` is an offence, package-wide. It exists to hold up the convention
  `registry-completeness` resolves by: without it, a file reached through an
  explicit path is reported as never compiled when it compiles fine. Three
  documents described that standard and no rule enforced it. `cfg_attr`-gated
  paths are left alone as the one honest use. Zero offences across ten
  repositories. [R018](ADRs/R018-ADR-DeclaredByNameRule.md)
- **`arrange-act-assert`** -- a test reads `Arrange`, then one or more
  `Act`/`Assert` pairs, sections separated by a blank line. The original
  motivating example for the tool, shipped seventeenth. Markers expand to the
  phases they name and the expansion must match, so the merged forms need no
  special case. The markers are comments, which `syn` discards, so the rule
  reads lines and skips every line a literal occupies -- without which it
  reports this crate's own Rust-in-a-raw-string fixtures. 45 offences across the
  family, 0 here. [R017](ADRs/R017-ADR-ArrangeActAssertRule.md)
- **`paired-test-file`** -- a `tests/a/b_tests.rs` names the source file it
  exercises and `src/a/b.rs` exists, matched by path rather than by name alone.
  The other side of the pairing from `twin4rust`, and the direction nothing
  checked: a test file outlives the module it was named for silently, still
  compiling and still passing. Found 40 tests in four such files in
  `etheram-ibft/node`, and independently flagged the same eight `grip4rust`
  files `registry-completeness` found never compiled. `all_tests.rs` and
  `_proptest_tests.rs` are exempt; a harness crate skips the rule.
  [R016](ADRs/R016-ADR-PairedTestFileRule.md)
- **`test-file-name-postfix`** -- a file under `tests/` holding at least one
  test is named `<X>_tests.rs`. Closes the side of the mirrored-layout pairing
  nothing enforced: `twin4rust` starts from a source file and looks for its
  test, so a file full of tests under any other name was invisible to every tool
  in the family. One direction only. `src/` and registries are exempt, because
  the rule that owns each already reports them and this rule's correction would
  be wrong for both. Zero offences across the family.
  [R015](ADRs/R015-ADR-TestFileNamePostfixRule.md)

## Version 0.6.0

### Rules

- **`test-naming`** -- a test's name has at least three underscore-separated
  parts, following `<method>_<conditions>_<result>`. The name and nothing else:
  three earlier versions tried to verify the leading part was the method under
  test and all three accused correct code across 1559 tests, taking 592 offences
  down to 5. [R012](ADRs/R012-ADR-TestNamingRule.md)
- **`tested-public-api`** -- every public entry point in `src/` is called by at
  least one test, matched on name and arity. Call sites are gathered from macro
  token streams as well as parsed expressions, since a test's assertion lives in
  `assert!` and never becomes syntax. Found six printer builders shipped
  untested in 0.4.0. Under-reports by design.
  [R013](ADRs/R013-ADR-TestedPublicApiRule.md)
- **`pure-traits`** -- a trait declares, it does not implement: no method in a
  `trait` declaration in `src/` may have a default body. The other direction,
  that every implementor implements every method, is `rustc`'s `E0046` and needs
  no rule -- the same split `registry-completeness` made. Four offences across
  the family, three of them in this crate's own `Rule` trait; the other six
  repositories hold 21 trait methods and no defaults at all. Associated types
  and constants may still default; blanket impls are not caught.
  [R014](ADRs/R014-ADR-PureTraitsRule.md)

### Trait surface

- `Rule` has no default bodies. Every rule answers all six questions in its own
  file -- `name`, `check`, `check_workspace`, `is_configured`, `requirement`
  and `explanation` -- including the answers that are "nothing", so that a
  rule's file says which question it is about instead of leaving it to be
  inferred from an absence. It began at four methods and 27 such bodies; each
  method added since has been added the same way, breaking every rule at once
  rather than compiling silently.
- `Rule::is_configured` is answered explicitly by every rule. Its old default of
  `true` meant a new rule was configured because nobody said otherwise, which is
  the silent pass this tool exists to catch.

## Version 0.4.0

### Rules

- **`directory-file-count`** -- a directory holds at most 20 `.rs` files, not
  counting its own index. `max-files-per-directory` in `stern4rust.toml` changes
  it; the only rule whose number is taste rather than fact. Ten offences across
  five of eight repositories. [R010](ADRs/R010-ADR-DirectoryFileCountRule.md)
- **`directory-subfolder-count`** -- at most 5 subfolders per directory, checked
  at every level. The counterweight, so splitting is not the answer to
  everything. Finds nothing today and says so.
  [R011](ADRs/R011-ADR-DirectorySubfolderCountRule.md)

### Autofix

- `--fix` repairs `test-file-structure` offences: item order within a section,
  section order, and blank lines. Everything else is reported untouched.
- Works from `syn` spans, moving whole line ranges without reading them, so a
  string literal holding Rust travels like any other line.
- Only touches files `test-file-structure` governs; never reorders imports,
  which is rustfmt's decision; never loses the preamble or a trailing comment.
- `fixed=N` in the summary and `files_fixed` in the JSON. The checks run against
  the repaired tree, so the report is the truth after fixing.

### Baselines

- `--write-baseline` records the current offences and exits clean;
  `--baseline <PATH>` judges against one. Discovered as
  `stern4rust-baseline.json` beside the manifest when nobody names one.
- Keyed on file + rule + description, **never the line**, so an offence that
  moved is still the same offence.
- Counts rather than a set: fixing one of two identical offences and adding
  another passes; adding a third does not.
- Every run that used one names it and states how many offences it suppressed;
  `baselined=N` in the summary and the JSON. Entries matching nothing are
  reported as stale.
- A baseline that was asked for and is missing is an error, not an empty one.

### Configuration file

- `stern4rust.toml` beside the manifest, holding `header-file`,
  `offence-threshold`, `rules`, `skip`, `exclude`, `baseline`,
  `data-traits`, `max-files-per-directory` and
  `max-subfolders-per-directory`. Every key optional.
- The command line wins per setting; for the list settings that is replacement
  rather than merging.
- An unknown key or an unparseable file is an error, not a silently ignored
  line. A missing file is the ordinary case and is not.
- `header-file` resolves relative to the config, so a checkout works anywhere.
- The report names the config it used, and the JSON carries `config_file`.

### Excludability

- `--exclude <GLOB>`, repeatable, matched as a glob against the package-relative
  path, separators normalised so a checked-in pattern works on every platform.
- Every pattern is named in the report with the files it removed, including
  zero; `files_excluded=N` in the summary and an `exclusions` array in the JSON.
- A pattern that matched nothing is called out by name. An uncompilable pattern
  is an error, exit `1`.
- Exclusion happens after the walk rather than by pruning it, because a tree
  that is never entered cannot be counted.

### Rules

- **`registry-completeness`** -- a registry declares every module beside it, so
  no file goes uncompiled. Only the silent direction is checked: `pub mod x;`
  with no `x.rs` is a compile error rustc already reports, while an orphan
  `x.rs` produces no error and no warning. Found 8 never-compiled test files in
  `grip4rust`. [R009](ADRs/R009-ADR-RegistryCompletenessRule.md)
- **`imported-paths`** -- a function is called through a name the file imported,
  not through a path. One imported segment stays legal (`use std::fs;` with
  `fs::read_to_string(...)`); a path no import names does not. Type qualifiers
  are left alone, told apart from modules by case. The first rule to apply to
  test files as well as productive ones.
  [R008](ADRs/R008-ADR-ImportedPathsRule.md)
- **`module-registry`** -- a `lib.rs` or `mod.rs` outside `tests/` holds the
  header, inner attributes, `extern crate alloc;` and `pub mod` declarations
  only. Catches the re-export shim where it forms.
  [R006](ADRs/R006-ADR-ModuleRegistryRule.md)
- **`single-implemented-type`** -- a source file holds at most one type that is
  both declared there and carries an impl block. Plain data declarations are
  unlimited. [R007](ADRs/R007-ADR-SingleImplementedTypeRule.md)
- `RegistryPolicy` -- the shared seam letting one parser answer the registry
  question differently for `src/` and `tests/`.
- `Rule::is_configured` -- a rule answers for itself whether it has what it needs,
  so the registry names no rule in particular and keeps one list of rules rather
  than two.

## Version 0.3.0

### Rule selection

- `--rule <NAME>` and `--skip <NAME>`, both repeatable. `--rule` selects,
  `--skip` subtracts, skipping wins. Default is every rule, nothing excluded.
- Every report names the rules it applied, and names the ones it did not with
  the reason: `(skipped)` or `(needs --header-file)`. Three states, not two.
- `rules_applied`, `rules_skipped`, `rules_unconfigured` in the summary line and
  the JSON.
- An unknown rule name and `--rule header` without `--header-file` are both
  errors (exit `1`) rather than switches that quietly match nothing.

## Version 0.2.0

### Rules

- **`readable-source`** — every `.rs` file can be read and parsed. Registered
  first, because its failure explains every other rule's silence about the same
  file. [R004](ADRs/R004-ADR-ReadableSourceRule.md)
- **`header`** — every `.rs` file opens with the repository's header, supplied
  by `--header-file`. Exact after normalisation; one offence per file, carrying
  the whole expected header. [R001](ADRs/R001-ADR-HeaderRule.md)
- **`test-file-structure`** — header, imports, constants, helpers, tests; each
  group alphabetical; spacing part of the shape. `Helpers` defined by exclusion.
  [R002](ADRs/R002-ADR-TestFileStructureRule.md)
- **`test-free-source`** — no `#[test]`, `#[cfg(test)]` or `#[cfg_attr(test, …)]`
  outside `tests/`. Feature gates untouched.
  [R005](ADRs/R005-ADR-TestFreeSourceRule.md)
- **`tests-layout`** — one `tests/all_tests.rs`, a `mod.rs` in every subfolder
  on the way down, both holding only the header and `pub mod` declarations.
  [R003](ADRs/R003-ADR-TestsLayoutRule.md)

### Analysis

- AST-structural via `syn`, with `span-locations` for item positions. No type
  resolution, no build required — the tool runs on any syntactically valid
  source.
- Comment folding: `//` lines above an item count as part of that item, so a
  documented test is not a spacing offence.
- Predicate scanning for `cfg`/`cfg_attr`, by identifier rather than substring,
  so `any(test, …)` and `not(test)` are caught while `feature = "test"` is not.
- Normalisation once, in `SourceFile`: BOM stripped, `\r` stripped, paths
  forward-slashed. No rule can forget it.
- Whole-package read before judging, which the tree-wide rules require and which
  removes any dependence on walker order.

### Resolution

- `--manifest-path` and `--package`, resolved through `cargo_metadata`.
- `target/`, `.git/` and **any directory holding its own `Cargo.toml`** are not
  walked. A nested package is a different package.

### Reporting

- Text table, columns sized to contents, each offence followed by an indented
  `fix:` line.
- `--format json` — the same run as a document: `files_scanned`,
  `offences_found`, `offences_reported`, `offences_omitted`,
  `offence_threshold`, `rules_broken`, and the offence array. Every key always
  present, so the shape never varies.
- Every offence carries a **required** `correction`, plus optional `subject` and
  `expected`.
- `--offence-threshold N` (default 100, `0` for all) caps what is **printed**.
  The summary, the omitted count and the exit code all see every offence.
- Offences sorted by file, then line, then rule.
- Exit codes `0` / `1` / `2`, with `2` distinct from `1` so a wrapper can tell a
  finding from a broken CI step.

### Packaging

- Publishes as `cargo-stern4rust`, `cargo-grout4rust` and `cargo-shuck4rust`, so
  cargo resolves `cargo stern4rust`, `cargo grout4rust` and `cargo shuck4rust`.
  Since 0.19.0 the engine is a crate of its own, `stern4rust-core` (library
  `stern4rust`), since 0.28.0 the shell is too, `stern4rust-cli`, and since
  0.29.0 each tool's rules; every crate pins the engine, the shell and its
  rules exactly -- see the [CHANGELOG](../CHANGELOG.md).
- `Args::without_cargo_subcommand` — the argv fixup every cargo subcommand
  needs, conditional and positional, so a package named `stern4rust` survives.
- `[package.<name>]` sections — one `stern4rust.toml` at a workspace root
  configures every member and one call judges them all. Precedence runs command
  line, package, root, default, replacing rather than merging; `baseline` and
  `offence-threshold` are root-only; a section naming no scanned package is an
  error.
- Manifest data resolved per package — the licence and the dependency list come
  from the package being walked rather than once for the run, which is what lets
  `spdx-matches-manifest` apply to a workspace at all.
- A roster per package in the report, stated once where they agree so an
  ordinary run is unchanged, and a block each where they differ.
