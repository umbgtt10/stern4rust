# Rules

Forty-one rules, each independent, each naming itself in the report, held by three
tools on one engine: [stern4rust](STERN4RUST_RULES.md) the shape and the style
of a workspace, [grout4rust](GROUT4RUST_RULES.md) its design, and
[shuck4rust](SHUCK4RUST_RULES.md) its tests and their reach. Each tool's
document is the reference for its rules, and the reasoning behind each one is
in its ADR; this page says which rule is whose, and what all of them share. See
[ADR-ThreeToolsOneEngine](ADRs/ADR-ThreeToolsOneEngine.md).

Every offence carries a **correction** as well as a description — what to do,
not only what is wrong — and the field is required, so a rule cannot be added
without answering it.

Each rule also carries an **explanation** — what it wants, a scrap of source
that breaks it and the same scrap put right — and that field is required too.
`cargo <tool> --rules` prints that tool's rules, in text or with
`--format json`, without scanning anything. See
[ADR-RulesExplainThemselves](ADRs/ADR-RulesExplainThemselves.md).

| rule | ADR | needs configuration | tool |
|---|---|---|---|
| `readable-source` | [R004](ADRs/R004-ADR-ReadableSourceRule.md) | no | every tool |
| `arrange-act-assert` | [R017](ADRs/R017-ADR-ArrangeActAssertRule.md) | no | [shuck4rust](SHUCK4RUST_RULES.md) |
| `declared-by-name` | [R018](ADRs/R018-ADR-DeclaredByNameRule.md) | no | [stern4rust](STERN4RUST_RULES.md) |
| `directory-file-count` | [R010](ADRs/R010-ADR-DirectoryFileCountRule.md) | optional, default 20 | [stern4rust](STERN4RUST_RULES.md) |
| `directory-subfolder-count` | [R011](ADRs/R011-ADR-DirectorySubfolderCountRule.md) | optional, default 5 | [stern4rust](STERN4RUST_RULES.md) |
| `imported-paths` | [R008](ADRs/R008-ADR-ImportedPathsRule.md) | no | [stern4rust](STERN4RUST_RULES.md) |
| `injected-time` | [R034](ADRs/R034-ADR-InjectedTimeRule.md) | no | [grout4rust](GROUT4RUST_RULES.md) |
| `records-and-objects` | [R035](ADRs/R035-ADR-RecordsAndObjectsRule.md) | no | [grout4rust](GROUT4RUST_RULES.md) |
| `record-home` | [R037](ADRs/R037-ADR-RecordHomeRule.md) | no | [grout4rust](GROUT4RUST_RULES.md) |
| `injected-dependencies` | [R038](ADRs/R038-ADR-InjectedDependenciesRule.md) | no | [grout4rust](GROUT4RUST_RULES.md) |
| `constructor-injection` | [R041](ADRs/R041-ADR-ConstructorInjectionRule.md) | no | [grout4rust](GROUT4RUST_RULES.md) |
| `registry-completeness` | [R009](ADRs/R009-ADR-RegistryCompletenessRule.md) | no | [stern4rust](STERN4RUST_RULES.md) |
| `paired-test-file` | [R016](ADRs/R016-ADR-PairedTestFileRule.md) | no | [stern4rust](STERN4RUST_RULES.md) |
| `test-file-name-postfix` | [R015](ADRs/R015-ADR-TestFileNamePostfixRule.md) | no | [stern4rust](STERN4RUST_RULES.md) |
| `test-file-structure` | [R002](ADRs/R002-ADR-TestFileStructureRule.md) | no | [shuck4rust](SHUCK4RUST_RULES.md) |
| `test-free-source` | [R005](ADRs/R005-ADR-TestFreeSourceRule.md) | no | [stern4rust](STERN4RUST_RULES.md) |
| `tests-layout` | [R003](ADRs/R003-ADR-TestsLayoutRule.md) | no | [stern4rust](STERN4RUST_RULES.md) |
| `timeless-tests` | [R033](ADRs/R033-ADR-TimelessTestsRule.md) | no | [shuck4rust](SHUCK4RUST_RULES.md) |
| `module-registry` | [R006](ADRs/R006-ADR-ModuleRegistryRule.md) | no | [stern4rust](STERN4RUST_RULES.md) |
| `ordered-imports` | [R019](ADRs/R019-ADR-OrderedImportsRule.md) | no | [stern4rust](STERN4RUST_RULES.md) |
| `spdx-matches-manifest` | [R020](ADRs/R020-ADR-SpdxMatchesManifestRule.md) | `license` in the manifest | [stern4rust](STERN4RUST_RULES.md) |
| `workspace-dependencies` | [R021](ADRs/R021-ADR-WorkspaceDependenciesRule.md) | no | [stern4rust](STERN4RUST_RULES.md) |
| `distinct-dev-dependencies` | [R039](ADRs/R039-ADR-DistinctDevDependenciesRule.md) | no | [stern4rust](STERN4RUST_RULES.md) |
| `single-implemented-type` | [R007](ADRs/R007-ADR-SingleImplementedTypeRule.md) | no | [grout4rust](GROUT4RUST_RULES.md) |
| `named-subject` | [R023](ADRs/R023-ADR-NamedSubjectRule.md) | no | [stern4rust](STERN4RUST_RULES.md) |
| `owned-functions` | [R024](ADRs/R024-ADR-OwnedFunctionsRule.md) | no | [grout4rust](GROUT4RUST_RULES.md) |
| `pure-traits` | [R014](ADRs/R014-ADR-PureTraitsRule.md) | no | [grout4rust](GROUT4RUST_RULES.md) |
| `returned-mutations` | [R022](ADRs/R022-ADR-ReturnedMutationsRule.md) | no | [grout4rust](GROUT4RUST_RULES.md) |
| `owned-state` | [R042](ADRs/R042-ADR-OwnedStateRule.md) | no | [grout4rust](GROUT4RUST_RULES.md) |
| `immutable-returns` | [R028](ADRs/R028-ADR-ImmutableReturnsRule.md) | no | [grout4rust](GROUT4RUST_RULES.md) |
| `distinct-tuple-elements` | [R029](ADRs/R029-ADR-DistinctTupleElementsRule.md) | no | [stern4rust](STERN4RUST_RULES.md) |
| `leading-constants` | [R031](ADRs/R031-ADR-LeadingConstantsRule.md) | no | [stern4rust](STERN4RUST_RULES.md) |
| `shared-constants` | [R032](ADRs/R032-ADR-SharedConstantsRule.md) | no | [stern4rust](STERN4RUST_RULES.md) |
| `implemented-in-one-file` | [R026](ADRs/R026-ADR-ImplementedInOneFileRule.md) | no | [grout4rust](GROUT4RUST_RULES.md) |
| `public-or-private` | [R025](ADRs/R025-ADR-PublicOrPrivateRule.md) | no | [shuck4rust](SHUCK4RUST_RULES.md) |
| `ordered-impl-functions` | [R027](ADRs/R027-ADR-OrderedImplFunctionsRule.md) | no | [stern4rust](STERN4RUST_RULES.md) |
| `typed-errors` | [R030](ADRs/R030-ADR-TypedErrorsRule.md) | no | [grout4rust](GROUT4RUST_RULES.md) |
| `test-naming` | [R012](ADRs/R012-ADR-TestNamingRule.md) | no | [shuck4rust](SHUCK4RUST_RULES.md) |
| `tested-public-api` | [R013](ADRs/R013-ADR-TestedPublicApiRule.md) | no | [shuck4rust](SHUCK4RUST_RULES.md) |
| `behaviour-tests` | [R040](ADRs/R040-ADR-BehaviourTestsRule.md) | no | [shuck4rust](SHUCK4RUST_RULES.md) |
| `header` | [R001](ADRs/R001-ADR-HeaderRule.md) | `--header-file` | [stern4rust](STERN4RUST_RULES.md) |

`--rule <NAME>` applies only the named rules; `--skip <NAME>` subtracts. Both
repeatable, both default to everything, and skipping wins over selecting. Every
report names the rules it applied; a run that did not apply all of them says
`All applied rules are satisfied` and names each absence with its reason --
`(skipped)` or what the rule was waiting for, such as `(needs --header-file)`. The JSON carries `rules_applied`,
`rules_skipped` and `rules_unconfigured`. An unknown rule
name is an error, as is `--rule header` without `--header-file`. See
[ADR-RuleSelection](ADRs/ADR-RuleSelection.md).

A rule with nothing to work from is left out of the registry rather than
registered and silently passing -- and is then named in the report as not
applied, so a clean run cannot be mistaken for "the header rule passed" when it
never ran.

## What is not walked

- `target/` — generated code nobody wrote
- `.git/`

`--exclude <GLOB>` removes further paths, repeatable and matched against the
package-relative path. It is not a silent skip: every pattern is named in the
report with the number of files it removed, `files_excluded=N` sits in the
summary, and a pattern that matched **nothing** is called out by name so a dead
exclusion can be deleted rather than trusted. An uncompilable pattern is an
error. See [ADR-ExclusionsAreCounted](ADRs/ADR-ExclusionsAreCounted.md).

Nothing else is skipped by default. A nested package with its own `Cargo.toml`
is walked like any other directory: a manifest is a fact about cargo, not about whose conventions
apply, and skipping on sight let a whole tree go unreported with nothing in the
report saying so. Sample code a tool analyses belongs beside the package rather
than inside it — see
[ADR-WalkEveryFileInThePackage](ADRs/ADR-WalkEveryFileInThePackage.md) and
[OPEN_POINTS.md](OPEN_POINTS.md).

## Output

The table is the default. `--format json` renders the same run as a document
with a stable shape, for a gate script or an agent. `--offence-threshold N`
caps how many offences are **printed** — never how many are counted, and never
the exit code.

Exit codes: `0` clean, `1` could not run, `2` at least one rule broken. Only `2`
is a finding. See [ADR-ExitCodeContract](ADRs/ADR-ExitCodeContract.md).
