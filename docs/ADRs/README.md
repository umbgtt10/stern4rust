# Architecture Decision Records

Each ADR documents one load-bearing decision behind `cargo-stern4rust`,
`cargo-grout4rust` and `cargo-shuck4rust` — succinct, self-contained, citable on
its own. A rule's ADR keeps the number it was given while the three were one
tool.

There are two kinds, and the filename says which.

**`R<NNN>-ADR-<Name>.md` — one per rule.** A rule is the unit a reader argues
with when it fails their build, so it is the unit that has to justify itself.
The number is the rule's identity: it is allocated in the order the rules were
built, never reused, and a superseded ADR keeps its number and says what
replaced it, so a reference to `R002` in a commit message or a code comment
stays resolvable forever. An ADR replaced before its rule ever shipped is the
exception: it moves to `docs/history/`, tagged `[SUPERSEDED]`, because its number continues with its replacement and
nothing published ever pointed at it. A rule also has an identity *outside* these docs —
it prints its own name in every offence it emits — which is what the number
indexes onto.

**`ADR-<Name>.md` — everything else.** The exit-code contract, the shape of
the report, the seams in the `Rule` trait. These are unnumbered, as in
`crap4rust` and `twin4rust`, because they have no external referent to index
against and the name is a better identifier than a number would be:
`ADR-ExitCodeContract` says more than `A002` ever could.

The split is also legible in a directory listing. Anything with an `R` is a
rule; anything without is the machinery the rules run on.

**A path an ADR cites is relative to the core package, `core/`,** where the rules and their tests lived when it was
written; one in the cli or the xtask says so with its `cli/` or `xtask/` prefix. Since 0.29.0 a rule lives in its
tool's crate -- `rules/stern/`, `rules/grout/` or `rules/shuck/` -- under `src/rules/`, and the readers only it uses
under that crate's `src/finding/` (grout's dependency analysis under `src/dependencies/`); the ADRs keep the paths
they were written with.

## Rules

| ADR | Rule | Decision |
|---|---|---|
| [R001](R001-ADR-HeaderRule.md) | `header` | The expected header is data supplied by `--header-file`, not a constant; a file satisfies the rule when its first N lines match exactly after normalisation, and exactly one offence — the first divergence — is reported per file. |
| [R002](R002-ADR-TestFileStructureRule.md) | `test-file-structure` | A test file is four sections in a fixed order, each alphabetical, with spacing as part of the shape — and `Helpers` is defined by exclusion so the set of item kinds stays closed. *Amended 2026-10-26: an attributed import is named and ordered by its `use` line, as rustfmt orders it.* |
| [R003](R003-ADR-TestsLayoutRule.md) | `tests-layout` | A tests folder is reached through exactly one `all_tests.rs` and a `mod.rs` in every subfolder on the way down. |
| [R004](R004-ADR-ReadableSourceRule.md) | `readable-source` | Every `.rs` file must be readable and must parse, and failing either is an offence rather than a reason to say nothing — a file the tool cannot read otherwise reads as a file with nothing wrong with it. |
| [R007](R007-ADR-SingleImplementedTypeRule.md) | `single-implemented-type` | A source file holds at most one type that is both declared there and carries an impl block. Plain data declarations are unlimited -- they are not subjects. *Amended 2026-10-25: a subject is an object -- a record or data enum with only value-trait impls is not one.* |
| [R006](R006-ADR-ModuleRegistryRule.md) | `module-registry` | A `lib.rs` or `mod.rs` outside `tests/` holds the header, inner attributes, `extern crate alloc;` and `pub mod` declarations -- nothing else. Catches the re-export shim where it forms. |
| [R005](R005-ADR-TestFreeSourceRule.md) | `test-free-source` | Tests live in `tests/` and the production source tree carries none of them; `#[cfg(test)]`, `#[cfg_attr(test, ...)]` and test-attributed functions are all offences outside `tests/`. The line is `test` — feature gates ship to somebody and are left alone. |
| [R008](R008-ADR-ImportedPathsRule.md) | `imported-paths` | Anything the file names -- a function, a type, a trait, a macro, a variant in a pattern -- is reached through a name it imported, not through a path. One imported segment stays legal; a path no import names does not. Type qualifiers are told from modules by case. |
| [R009](R009-ADR-RegistryCompletenessRule.md) | `registry-completeness` | A registry declares every module beside it. Only the silent direction is checked -- `pub mod x;` with no `x.rs` is a compile error rustc already reports, while an orphan `x.rs` produces no error and no warning at all. |
| [R010](R010-ADR-DirectoryFileCountRule.md) | `directory-file-count` | A directory holds at most 20 `.rs` files, not counting its own index. The one rule whose number is taste rather than fact, which is why the limit is configuration. |
| [R011](R011-ADR-DirectorySubfolderCountRule.md) | `directory-subfolder-count` | At most 5 subfolders per directory, checked at every level. The counterweight to R010, so a folder per file is not the cheapest way to satisfy it. |
| [R012](R012-ADR-TestNamingRule.md) | `test-naming` | A test's name has at least three underscore-separated parts. The name and nothing else -- three attempts to verify the leading part was the method under test each accused correct code, and were abandoned. |
| [R013](R013-ADR-TestedPublicApiRule.md) | `tested-public-api` | Every public entry point is called by at least one test, matched on name and arity. The question R012 gave up on, asked from the declaration instead of the name. |
| [R019](R019-ADR-OrderedImportsRule.md) | `ordered-imports` | Imports in `src/` run in alphabetic order, on the pairs where the alphabet is the authority. Reuses `ImportPath`, because `cargo fmt` runs first and orders `self`/`super`/`crate` and uppercase paths itself -- demanding the alphabet there writes a file no edit can make green. *Amended 2026-10-26: the path is what follows `use`, so a restricted visibility decides nothing; a pair the style editions order apart -- `item2` against `item10` -- stands down.* |
| [R021](R021-ADR-WorkspaceDependenciesRule.md) | `workspace-dependencies` | A workspace declares its dependencies once, in the root, and every member takes them with `.workspace`. The three requirements asked for are one check -- `cargo` refuses to build a `workspace = true` the root does not declare. Read from the TOML, since resolution erases how a dependency was written. |
| [R020](R020-ADR-SpdxMatchesManifestRule.md) | `spdx-matches-manifest` | Every file's `SPDX-License-Identifier` says what the manifest's `license` says. The first rule configured from the package being judged rather than a flag, so it needs no `--header-file`; a manifest naming no licence leaves it unconfigured rather than offended. |
| [R018](R018-ADR-DeclaredByNameRule.md) | `declared-by-name` | A module is declared by name; `#[path = "..."]` on a `mod` is an offence. It exists to hold up the convention `registry-completeness` resolves by -- without it that rule reports a perfectly compiled file as never compiled. `cfg_attr`-gated paths are left alone. |
| [R017](R017-ADR-ArrangeActAssertRule.md) | `arrange-act-assert` | A test reads `Arrange` then one or more `Act`/`Assert` pairs, sections separated by a blank line. The markers are comments, which `syn` discards, so the rule reads lines -- and skips the lines every literal occupies, without which it reports this repository's own string fixtures. |
| [R016](R016-ADR-PairedTestFileRule.md) | `paired-test-file` | A `tests/a/b_tests.rs` names the source file it exercises and `src/a/b.rs` exists, matched by path rather than by name alone. The other side of the pairing from `twin4rust`. `_proptest_tests.rs` and `all_tests.rs` are exempt; a harness crate skips the rule. |
| [R015](R015-ADR-TestFileNamePostfixRule.md) | `test-file-name-postfix` | A file under `tests/` holding at least one test is named `<X>_tests.rs`. One direction only -- holding a test obliges the name. `src/` and registries are exempt because the rule that owns each already reports them, and this rule's correction would be wrong for both. |
| [R014](R014-ADR-PureTraitsRule.md) | `pure-traits` | No method in a `trait` declaration may have a default body -- a default hides which question an implementor actually answered. The other half, that every implementor implements every method, is `rustc`'s `E0046` and needs no rule. |
| [R022](R022-ADR-ReturnedMutationsRule.md) | `returned-mutations` | A function returns its output; a `&mut` parameter -- or one structurally containing a mutable reference -- is an offence. `&mut self`, trait impls (reported at the declaration instead) and `Fn`-trait/bare-fn callback contracts are left alone. *Amended 2026-10-25: a plain constructor storing a `&mut` unchanged is not reported; the field that stores it is, by R042.* |
| [R023](R023-ADR-NamedSubjectRule.md) | `named-subject` | A source file is named after its subject: a type it implements, or with none, a trait or type it declares. The stem may be the type's name or its last words. Entry points, module roots, `tests/`, `benches/`, `examples/` and `src/bin/` are exempt. *Amended 2026-10-25: the candidates are R007's amended subjects.* |
| [R024](R024-ADR-OwnedFunctionsRule.md) | `owned-functions` | A file with a subject -- a type, a trait or an impl block -- holds no free function. Functions a framework or the language requires free, and `main` in an entry file, are left out; so are `tests/`, `lib.rs`, `mod.rs` and `build.rs`. |
| [R025](R025-ADR-PublicOrPrivateRule.md) | `public-or-private` | An item is `pub` or private, a method included; `pub(crate)`, `pub(super)`, `pub(self)` and `pub(in ...)` are offences -- the third state escapes R013 and every test in `tests/`. A method's correction reads the package's call sites, any other item's the identifiers its other files use. Methods were adopted by baseline, 124 offences in eleven repositories; amended 2026-11-29 to every item another rule does not judge. |
| [R026](R026-ADR-ImplementedInOneFileRule.md) | `implemented-in-one-file` | A type's inherent impl blocks sit in one file of its package -- the converse of R007, and what lets R025's `fn` mean private to the type. Names declared in two files are alternatives; impls a `#[cfg]` selects are offered a trait per platform; trait impls are left alone. Four types in three repositories. |
| [R027](R027-ADR-OrderedImplFunctionsRule.md) | `ordered-impl-functions` | An inherent impl lists constructors (fewest parameters first), then `pub` functions, then the rest, each alphabetical; constants and types ahead. Ships with `--fix`, which moves whole line ranges from `syn` spans and declines a block it cannot reorder without losing content: 729 blocks out of order across the family, none declined. |
| [R028](R028-ADR-ImmutableReturnsRule.md) | `immutable-returns` | A function does not hand out a mutable reference: no return type that is or contains `&mut`. `&'static mut`, trait impls and callback contracts are left alone. R022's mirror; two offences in the family. |
| [R029](R029-ADR-DistinctTupleElementsRule.md) | `distinct-tuple-elements` | A tuple in a return type repeats no element type, wrapped or not, public or private -- where position is the only thing telling two values apart, a struct names them. 86 offences, one of them this crate's own. |
| [R030](R030-ADR-TypedErrorsRule.md) | `typed-errors` | A library's public functions fail with an error type of their own, not `String`, `&str` or `Box<dyn Error>`. Binaries are left alone and harnesses skip it by configuration; adopted by baseline. 250 offences across the family, five in every `xtask` it shares. |
| [R031](R031-ADR-LeadingConstantsRule.md) | `leading-constants` | A source file reads header, imports, constants, then everything else; a module-level `const` or `static` after any other item is an offence. Ships with `--fix`, which declines what it cannot move as lines: 134 offences in nine repositories, every one fixable; seven already clean. |
| [R032](R032-ADR-SharedConstantsRule.md) | `shared-constants` | A module-level `const` is private, or `pub` in a constants file and read by two or more other files of the workspace, counted by name across every member. Restricted visibility is an offence; statics and associated constants are left alone. 228 offences, the census re-run with the tool, adopted by baseline. |
| [R033](R033-ADR-TimelessTestsRule.md) | `timeless-tests` | A test reads no clock and waits on no timer: `Instant::now`, sleeps, `tokio::time::timeout` and unseeded randomness in test code are offences, resolved through the file's imports; Tokio's paused clock is allowed, a `Duration` is a value, harnesses skip it. 127 test functions and 44 helpers, the census re-run with the tool's finders. Assesses an opt-in companion for `src/`, time through a port. |
| [R034](R034-ADR-InjectedTimeRule.md) | `injected-time` | Time reaches production code through a port: a clock read, a wait or a race in `src/` sits only in an implementation of a trait the package declares, or in a binary. Adopted as a guard on a core -- skipped at a runtime workspace's root, re-enabled by the packages meant to be time-free with `skip = []`, which now replaces the root's list. The protocol cores comply; 168 functions elsewhere, runtime and harnesses; a port is a trait the package or a dependency declares. |
| [R035](R035-ADR-RecordsAndObjectsRule.md) | `records-and-objects` | Every struct is a record (no behaviour: getters, plain constructors, `with_` steps and a fixed list of value traits do not count) or an object; a record's fields are all `pub` and it has no accessors, an object's are all private; a getter-only struct is an offence. 1,829 structs: 328 records, 1,501 objects. Replaces `private-fields` (2026-10-22, never released), now in `docs/history/`. |
| [R037](R037-ADR-RecordHomeRule.md) | `record-home` | A record or data enum lives private inside its only consumer, or `pub` in a file of its own when it is named in its crate's public API, used nowhere, or used by two or more files or another crate. 31 records and 18 enums move out, 19 and 4 move in. |
| [R038](R038-ADR-InjectedDependenciesRule.md) | `injected-dependencies` | A type does not build its own dependencies: a field declared as a trait receives only what the caller passed in, in constructors, `Default`, `From` and assignments; a builder -- a type with a consuming `build(self)` -- is the composition mechanism and is not judged. About 15 constructors. |
| [R039](R039-ADR-DistinctDevDependenciesRule.md) | `distinct-dev-dependencies` | A `[dev-dependencies]` entry repeating a `[dependencies]` entry of its manifest, written alike and adding nothing -- no feature, no default features, not an optional crate -- is an offence; matched on the key, which cargo forces a repeat to share, target tables judged as written, every package judged, workspace or not. Four in the family; a repeat adding `test-util` is left alone. |
| [R040](R040-ADR-BehaviourTestsRule.md) | `behaviour-tests` | A test that names a record of its package exercises some behaviour of it: one calling nothing but records' accessors and derived traits tests the compiler. |
| [R041](R041-ADR-ConstructorInjectionRule.md) | `constructor-injection` | A dependency enters a type through its constructor: no method or function takes one on each call. |
| [R042](R042-ADR-OwnedStateRule.md) | `owned-state` | A type owns the state it changes: no field of a struct or enum variant in `src/` holds a mutable reference. `&'static mut`, callback contracts, `#[cfg(test)]` and `tests/` are left alone. *Accepted 2026-12-23, grout4rust 0.3.0.* |

## Everything else

| ADR | Decision |
|---|---|
| [ADR-Baselines](ADR-Baselines.md) | Record the current offences and fail only on new ones, keyed on file + rule + subject with the line deliberately excluded so an offence that moved is the same offence. Counts rather than a set; every run that used one names it and says how many it hid. |
| [ADR-ExclusionsAreCounted](ADR-ExclusionsAreCounted.md) | `--exclude` reports every pattern with the number of files it removed, including zero, so a tree taken out of the report is something the reader can see rather than a silence. |
| [ADR-FixOnlyWhatIsSafe](ADR-FixOnlyWhatIsSafe.md) | `--fix` repairs only what can be moved without reading it -- item order, section order, blank lines -- working from `syn` spans, and never touches imports, which are rustfmt's decision. |
| [ADR-ExitCodeContract](ADR-ExitCodeContract.md) | `0` clean, `1` could-not-run, `2` rule-broken, and the line between `1` and `2` is whether the work can still be enumerated — a bad manifest is a `1`, one unreadable file among fifty is a `2`. |
| [ADR-LibrarySurfaceIsNotAnApi](ADR-LibrarySurfaceIsNotAnApi.md) | The `stern4rust` library is not a public API -- depend on the binary. Everything is `pub` because unit tests are forbidden and integration tests can only reach what is public, so the surface is as wide as the test suite needs and moves whenever the rules require it. *Amended 2026-10-28: the policy holds for both crates, `stern4rust-core` and `cargo-stern4rust`'s `stern4rust_cli`.* |
| [ADR-ManifestDataIsPerPackage](ADR-ManifestDataIsPerPackage.md) | The licence and the dependency list are read per package inside the scan loop rather than once for the run. `license` compared a set of distinct licences against a count of packages, so it could only ever answer for a single-package scan -- four members all declaring Apache-2.0 read as none declaring it. |
| [ADR-PerPackageConfiguration](ADR-PerPackageConfiguration.md) | One `stern4rust.toml` at the workspace root with a `[package.<name>]` section each, replacing rather than merging, so a whole workspace is judged in one call with rules that differ by member. `baseline` and `offence-threshold` stay root-only; a section naming no package is an error. |
| [ADR-MachineReadableReport](ADR-MachineReadableReport.md) | The table stays the default and `--format json` renders the same run as a document; every offence carries a required `correction` alongside its description, because a report worth reading is not the same as a report worth acting on. |
| [ADR-RuleSelection](ADR-RuleSelection.md) | `--rule` and `--skip`, both repeatable, with skipping winning over selecting; a run that switched rules off never claims all of them are satisfied. |
| [ADR-RulesExplainThemselves](ADR-RulesExplainThemselves.md) | Each rule says what it wants through `explanation()` on the trait, with no default body, so a rule cannot be added without answering it; `--rules` renders all twenty-one in either format from one list. |
| [ADR-TechnologyFreeCore](ADR-TechnologyFreeCore.md) | The rules are a `no_std` crate that touches no technology -- the source tree, the workspace, the config, the baseline and the renderer each behind a trait, implemented in `cli` -- so mutation testing them needs nothing but their own tests. |
| [ADR-ThreeToolsOneEngine](ADR-ThreeToolsOneEngine.md) | Three commands on one engine, from one repository: stern4rust the shape and the style of a workspace, grout4rust its design, shuck4rust its tests and their reach. The engine takes a `Tool`; each tool's rules are a crate of their own (0.29.0); each tool reads its own config file and baseline and refuses a setting another reads; every rule keeps its name, its ADR and its behaviour. |
| [ADR-WalkEveryFileInThePackage](ADR-WalkEveryFileInThePackage.md) | The walker skips `target/` and `.git/` and nothing else; a nested package with its own manifest is judged like any other directory, because a linter quietly declining to look at part of a tree is the silence this tool refuses. Supersedes the `0.2.0` nested-package skip. |
| [ADR-WorkspaceRuleSeam](ADR-WorkspaceRuleSeam.md) | `Rule` carries `check_workspace` beside `check`, because some offences are about a tree rather than a file — and the file that carries such an offence is usually the one that does not exist. Both are answered explicitly by every rule; the original defaults were removed by [R014](R014-ADR-PureTraitsRule.md). |

## Template

```markdown
# R<NNN>-ADR-<Name>   (a rule)
# ADR-<Name>          (anything else)

- **Status:** Accepted | Proposed | Superseded by <ADR>
- **Date:** YYYY-MM-DD

## Context
The forces and tension this resolves.

## Decision
The choice, in one quotable sentence.

## Forcing constraints / Evidence
Why this was forced, not freely chosen — the real evidence. `N/A` if none.

## Rejected alternatives
What we did not do, and why.

## Consequences
What it commits us to; what it costs; obligations pushed onto consumers.

## Enforcement
The specific test, gate, or structural mechanism that keeps it true.
`N/A` if purely structural.

## Related
Links to other ADRs (this repo, `crap4rust`, `twin4rust` or `iceberg4rust`)
and architecture docs.
```

Fields that do not apply are marked `N/A` rather than padded. Each ADR is a
snapshot of the decision as it stands today, not a changelog — state the
current shape as fact, don't narrate what an earlier version of this
document used to say.

## Two obligations specific to rule ADRs

An `R` ADR must say what the rule **does not** catch. A checking tool is read
as exhaustive by default, and a gap nobody wrote down is indistinguishable
from a gap nobody has yet hit.

It must also say what each of the rule's offences tells the reader to **do**.
`Offence::correction` is a required field rather than an optional one, so
every offence a rule can emit has an answer to "and now what?" — and the ADR
is where the wording of those answers is argued about rather than in a diff.

Neither obligation applies to the unnumbered ADRs, which decide how the tool
behaves rather than what it requires of a codebase.
