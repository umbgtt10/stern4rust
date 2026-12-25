# stern4rust

## Meaning

`stern4rust` is a cargo subcommand that holds a Rust workspace to its house
coding rules and names every file that breaks one -- and, since 0.28.0, the
repository of three such commands on one engine: `cargo-stern4rust` (the shape
and the style of a workspace, 21 rules), `cargo-grout4rust` (its design, 13)
and `cargo-shuck4rust` (its tests and their reach, 7). See
`docs/ADRs/ADR-ThreeToolsOneEngine.md`.

The rules are conventions, not correctness. `rustc` and `clippy` already own
correctness. These are the things a reviewer would otherwise have to say by
hand, every time, forever — and the ones that quietly stop being true across a
codebase the moment nobody is checking.

The rule set is **open by design**: there were to be fifteen to twenty of them,
there are forty-one today, and that is why they are three tools, each in a crate of
its own: `rules/stern`, `rules/grout`, `rules/shuck`. Each holds its rules under
`src/rules/`, its tool at its root -- `<tool>_tool.rs`, its names, files,
settings, fixers and preconditions, and `<tool>_rule_set.rs`, its rules in
report order -- and the readers only it uses under `src/finding/` (grout's
dependency analysis under `src/dependencies/`). Adding a rule costs a file under
its tool's `src/rules/`, its `pub mod` line, one entry in its tool's rule set, a
mirrored test file, an `R<NNN>` ADR (the next number, R042 onwards) and a
section in its tool's rules document -- and nothing in the engine, the walker,
the printer or any other rule. A reader two tools need belongs in the engine,
`core/src/finding/`.

`docs/STERN4RUST_RULES.md`, `docs/GROUT4RUST_RULES.md` and
`docs/SHUCK4RUST_RULES.md` are the canonical policy descriptions, and
`docs/RULES.md` says which rule is whose. If a rule's meaning changes, update its
tool's document, the rule and its tests together.

It is self-contained.

## Boundary Rule

This repository is **SELF-CONTAINED**.

The LLM **SHALL NOT cross its boundaries without asking**.

That means:
- do not inspect, edit, or rely on files outside `stern4rust/` unless the user explicitly asks
- do not pull assumptions from sibling repositories or crates
- do not propose cross-repository changes by default

## Quality Gates

### Mandatory after every change to `core/`, `rules/`, `cli/`, `tools/` or `xtask/`

Run gates:

`just stage1`
`just stage2`

If either gate is not green, the work is not complete.

Both run identically on Windows, Linux and macOS, and CI runs the same two
commands -- there is no second definition of the gates to drift out of step.

Stage 1 is formatting, clippy and tests -- cargo built-ins only, so it works on
a fresh checkout with none of the house tools installed. It moves no lock file:
`just ripe` plans each compatible move, and the round applies it under both
stages, where a `cargo update` would move more than the upgrade being checked.

Stage 2 is `cargo xtask stage2` -- a real crate under `xtask/`, gated like any
other code, rather than a script. Its gates come from serge4rust (crates.io
`serge4rust = "0.3.7"`), the house's gates as a library: each is a `Gate`
implementation constructed against a `CommandRunner` trait, so the argument
lists and the failure messages are covered by serge4rust's own integration
tests, and the stage, the runner, the failures, the crap report and the commit
scoring come with them. `xtask` keeps `main.rs`, which configures them with
this repository's constants, and the one gate no other repository runs -- the
own-rules gate, `xtask/src/gates/stern_self_gate.rs`, on serge4rust's traits,
with its tests, constructed once per tool. A gate that needs a change is changed
in serge4rust and released, never patched in place here. It runs fifteen
gates, in this order:

| gate | asks |
|---|---|
| Technology-free core, and each rules crate | do `core`, `rules/stern`, `rules/grout` and `rules/shuck` still touch no technology (four gates) |
| own rules: `cargo-stern4rust` | does this repository satisfy stern4rust's rules |
| own rules: `cargo-grout4rust` | does it satisfy grout4rust's |
| own rules: `cargo-shuck4rust` | does it satisfy shuck4rust's |
| `cargo shear` | is every declared dependency used, in the section that uses it |
| `cargo octopus4rust` | does any struct holding injected collaborators write two of them on one path in more methods, or tangle them more, than a threshold or its baseline allows |
| `cargo mudball4rust` | does every dependency, between files and between crates, follow the folder tree as one DAG, and has no crate grown more entangled |
| `cargo dry4rust` | did this change add duplicated code |
| `cargo crap4rust` | is any function complex and untested |
| `cargo twin4rust` | does every source file have a mirrored test file |
| `cargo iceberg4rust` | is any file's private implementation risk too high |
| `cargo deny` | do the dependencies carry an advisory, a refused licence or a foreign source |

The technology-free gates run **first**, one per crate that holds rules. They are
serge4rust's -- no tool to install -- and ask three things of `core` and of each
rules crate: that its manifest names only `globset`, `proc-macro2`, `quote` and
`syn` (and, for a rules crate, the engine), in any section (read from `cargo
metadata --no-deps`; a package missing from the metadata fails); that
`core/src/lib.rs` carries `#![no_std]` and `#![forbid(unsafe_code)]`, which
hand `core/src` to the compiler; and that no file under `core/src` or
`core/tests` reaches `std::{env,fs,io,net,os,process}`, a printing macro or a
file-system method of `Path`, read with syn so a string literal -- every rule's
example is one -- is data. The `core/src` scan is a backstop to the compiler;
`core/tests`, where std is linked, depends on it. Calls inside a macro's
arguments are not seen, and a method of one's own named like a file-system one
would be flagged -- which is why the port asking whether a path exists calls it
`contains`. Its fix is moving code into `cli`, which changes what every gate
behind it measures, and it takes a second. What it says of `core` it says of
each rules crate, over its `src` and `tests`.

The own-rules gates run **second**, behind the boundary and ahead of the rest --
stern4rust, grout4rust, then shuck4rust -- where the PowerShell script ran the
one tool last. Its corrections are renames, file moves
and directory splits, so a layout it is about to reject is one the others would
have measured for nothing -- the same reason every sibling repository puts
`stern4rust` ahead of the rest. It caught a misordered test in `xtask` on its
first run in that position.

cargo-shear runs **third**: its corrections edit manifests only -- a
dependency removed, or moved to the section that uses it -- so they change
nothing the gates behind it measure, and it takes a second. It runs `--locked`,
reading the lock file and never writing it, and `--deny-warnings`, so an
optional dependency no feature's code uses fails as an unused one does. A
dependency it cannot see used -- linked only for what it provides, declared
only to switch on a feature, used only by generated code -- goes in
`[package.metadata.cargo-shear] ignored`, and the gate refuses an entry without
its reason in the same table's `reasons`; there are none today. Pinned at
1.14.0, as CI installs it.

cargo-octopus4rust runs **fourth**, ahead of mudball4rust for the own rules'
reason: its corrections move methods off a struct and create files, which the
folder rule then measures. It reads every member, `xtask` too, and measures each
struct holding injected collaborators -- its arms -- by its crossings, the
methods whose path writes two arms, and its knot, the arms each method writes
beyond the first, and fails on a figure at a threshold (the tool's defaults)
or above `octopus4rust-baseline.json`. No struct reached one when the gate
arrived (2026-12-25), so there is no baseline file.

cargo-mudball4rust runs **fifth**: behind cargo-shear, whose corrections drop
dependencies it reads, and ahead of dry4rust, for the own rules' reason -- its
corrections are files moved between folders, which change what every gate
behind it measures. It reads every member, `xtask` too, and holds each import
between a crate's files, and each dependency between the workspace's crates, to
one DAG that follows the folder tree: a subfolder never imports its parent
folder's own files, and no folder's entries depend on each other in a loop. It
ranks each crate and the workspace by NCCD, and fails on an offence or a figure
beyond `mudball4rust-baseline.json`. The engine reached zero offences when the
gate arrived (2026-12-25): the source files went to `source/`, `traits/` was
dissolved, each port beside what it serves, and `syntax/` took the two parser
files `shapes/` and `signatures/` read. The baseline holds no offence, only the
figures. Re-record it only to record figures lower, with the owner's
permission: `cargo mudball4rust --write-baseline`.

`dry4rust` runs **sixth** for the same reason the own rules run early:
removing a duplicate moves code between files, which changes what the three
behind it measure. It makes one run from the workspace root over both published
crates' sources, so a copy from one into the other is seen, with the trees it
must not judge -- `xtask` and every crate's `tests`; tests repeat their
arrangement by design -- excluded by full path, because dry4rust matches an
exclusion as a substring of a file's path and a bare `tests` would also exclude
a checkout under a directory of that name. It checks with zero ceilings against
`dry4rust-baseline.json`, the duplication already there when the gate arrived. So it fails on what a change adds, not on what it
inherited; a duplicate removed is admitted, a copy added to a recorded group is
not.

It counts only code units of 25 AST nodes or more. Below that sit units whose
body is a single call: the accessors every rule must write -- `explanation`,
`check_workspace`, `applies_to` -- and a `check` that hands its two halves to
`SourceItems::offences`. Each such unit carries the `Rule` signature, so any two
look alike; at dry4rust's default of 10 they form groups that every rule added
would grow, failing the gate for a rule set that is open by design. 25 leaves
them out and still catches a rule's twelve-line `check` copied from another's,
which is what this gate first caught.

Re-record the baseline only to drop groups that are gone, never to admit new
ones, and at the same floor -- a baseline matches only at the floor it was
recorded at, and over the same trees: `cargo dry4rust --path "$PWD" --exclude "$PWD/xtask" --exclude "$PWD/core/tests" --exclude "$PWD/cli/tests" --exclude "$PWD/rules/stern/tests" --exclude "$PWD/rules/grout/tests" --exclude "$PWD/rules/shuck/tests" --min-nodes 25 --baseline "$PWD/dry4rust-baseline.json" baseline`.

They run each tool against this repository, built from this checkout's
`tools/` rather than from whatever is installed. A tool that enforces a rule it does not satisfy is not worth
installing -- and a rule this checkout breaks is a rule it is about to publish
-- so every `.rs` file here carries the header in `docs/header.txt`.

Every member is scanned by each tool: the engine, the three rules crates, the
shell, the three commands and `xtask`. The crate that runs the gates is not
exempt from the rules it exists to enforce. crap4rust, twin4rust and
iceberg4rust measure the eight published crates; `xtask` is not their bill.

cargo-deny runs **last**, and is the one gate that can turn red with nothing
changed: its advisories come from the RustSec database, so a newly published
one fails an untouched checkout, and it fetches that database over the network.
That is the point of it, and running last keeps it from hiding what the house
gates say about a change. `deny.toml` is the same file in every *4rust
repository and slotgate: licences MIT, Apache-2.0 and Unicode-3.0 -- the union
of what their trees carry -- crates.io as the only source, duplicate versions a
warning, and a wildcard requirement refused except a path dependency in an
unpublished crate. An accepted advisory goes in `[advisories] ignore` with its
id and its reason. The gate fetches the advisory database first, on its own and
up to three times, then checks `--frozen` -- locked and offline -- so a fetch
that keeps failing reports the gate as unable to run, never as an advisory
found. It decodes cargo-deny's exit code, one bit per failed check, into the
checks' names; a `deny.toml` it cannot read exits 1, as advisories does, and the
streamed output says which.

`cargo install just`
`cargo install cargo-llvm-cov`
`cargo install cargo-octopus4rust`
`cargo install cargo-mudball4rust`
`cargo install cargo-dry4rust`
`cargo install cargo-crap4rust`
`cargo install cargo-twin4rust`
`cargo install cargo-iceberg4rust`
`cargo install --locked cargo-shear --version 1.14.0`
`cargo install --locked cargo-deny --version 0.20.2`

### Every commit carries core's scores

The owner's rule of 2026-11-11: every commit message carries the grip and
braintax of `core`, and their ratio, scored as the commit stages it.
`.githooks/commit-msg` runs `cargo xtask grip-braintax` on the message's file,
which writes the scores in as a paragraph of their own above the trailers:
`core`'s `grip_absolute_total` over its `total_braintax` and their ratio, under
a title naming the releases of `cargo-grip4rust` and `cargo-braintax4rust` --
scores of different releases do not compare. The files under `core/` that the
index holds are exported into a scratch directory and scored there, so nothing
unstaged counts; `cli` and `xtask` are not scored. An amend scores again, in
place of the earlier scores; a message with no words is left alone, so git
still aborts its commit; a scoring that fails stops the commit, and
`--no-verify` skips it, deliberately. Git runs a repository's own hooks only
where a clone asks it to: `just hooks`, once a clone, on each machine.
`cargo xtask grip-braintax` with no file prints the scores.

`cargo install cargo-grip4rust`
`cargo install cargo-braintax4rust`

The three commands are deliberately not in that list; the gates build them from
this checkout.

All forty-one rules are enforced, with nothing skipped and nothing
unconfigured. `stern4rust.toml` names the header file, rather than the gate
script passing `--header-file`, so a hand-run of `cargo stern4rust` checks
exactly what the gate checks -- which is what every other repository in this
family does. grout4rust and shuck4rust need no file here: they run every rule
with nothing to configure. The flag still overrides the config and is still covered by tests;
it simply is not the only way in any more.

One consequence is worth knowing before writing a test here. Any test that
needs the *absence* of a config cannot point at this repository's own manifest,
because a `stern4rust.toml` now sits beside it. `probe_package` in
`cli/tests/invocation/entry_point_tests.rs` builds a package without one for
exactly that reason.

### Upgrades are planned by ripe4rust

`[workspace.metadata.ripe4rust]` in the root `Cargo.toml` names the gates an
upgrade has to pass, `gates = ["just stage1", "just stage2"]` -- the same two
every change here passes -- and the library others build against,
`published` names the engine, the shell and the three rules crates: the three
commands depend on them from crates.io, so a breaking upgrade of a dependency their public API
exposes, as syn is, is a breaking change of ours, and ripe4rust asks it rather
than calling it ripe. `just ripe` runs `cargo ripe4rust plan`: the
upgrades it finds, the toolchain and breaking versions among them, each with its
outcome and its reasons. The plan is information; it applies nothing, and an
upgrade it lists is still a decision of its own, in its own commit.

`cargo install cargo-ripe4rust`

## Layout

The repository is a workspace of nine members:

| member | what it is |
|---|---|
| `core/` | the engine: package `stern4rust-core`, library `stern4rust` -- the runner, settings, baselines, reporting, `readable-source` and the readers two or more tools share. `#![no_std]`, `#![forbid(unsafe_code)]`, no technology -- see "Technology-free core" below. Published. |
| `rules/stern/`, `rules/grout/`, `rules/shuck/` | each tool's rules, tool and own readers: packages `stern4rust-rules`, `grout4rust-rules`, `shuck4rust-rules`. Technology-free as the engine. Published. |
| `cli/` | the shell the three commands share: package `stern4rust-cli`, library `stern4rust_cli`. `Args`, the composition root `EntryPoint` over a `Tool`, the JSON report, and every adapter. Published. |
| `tools/stern/`, `tools/grout/`, `tools/shuck/` | the commands: packages `cargo-stern4rust`, `cargo-grout4rust`, `cargo-shuck4rust`, each a `main` handing the shell its tool. Published. |
| `xtask/` | gate orchestration, run as `cargo xtask`. `publish = false`. |

`core`, `cli`, `stern4rust-rules` and `cargo-stern4rust` share the workspace's
`version`; grout4rust's and shuck4rust's rules crate and command carry their
own. Every crate pins the engine, the shell and its rules crate exactly, `=` in
`[workspace.dependencies]`. `[workspace.lints.rust]`
forbids `unsafe_code` in every member and every target; `core` says so at its
crate root as well.

Giving each crate a directory of its own is load-bearing rather than
tidy-minded. While the crate sat at the repository root, its package directory
*was* the repository root, so a scan of the package walked `xtask/tests/**` and
reported its test functions as living "in the source tree" -- files belonging to
a different package entirely. `--package` does not narrow it, because the scope
is the directory. Giving each crate its own directory is what separates them.

Tests in `cli/tests/system/cargo_workspace_reader_tests.rs` assert facts about
this repository's own layout, so a change to it changes their answers rather
than breaking them: an unnamed scan resolves to all nine members, each named,
the root declares `[workspace.dependencies]`, and the workspace root is one
directory above the crate.

## Architecture

One rule, one file, one implementation.

- `Rule` (`core/src/rule.rs`) is the seam. A rule sees a single `SourceFile` and
  answers with what is wrong with it. It does not walk, does not print, and
  does not know which other rules exist.
- `Tool` (`core/src/tool.rs`) is one command over the engine: its name
  and version, its config file and baseline, the settings only it reads
  (`Setting`), its fixers, its preconditions and the `RuleSet` it builds over
  the workspace. The runner, the reports and the shell take all of it from the
  tool; nothing in the engine names a tool, and the engine's tests run a probe
  tool (`core/tests/support/probe_tool.rs`) whose rules report what the runner
  handed them.
- `RuleCatalog` (`core/src/rule_catalog.rs`) is what a run makes of a rule set,
  which rules it knows, applies, skips and leaves unconfigured;
  `RuleRegistry` (`core/src/rule_registry.rs`) and `RewriterRegistry` take the
  parts, as `injected-dependencies` asks.
  A rule with nothing to work from is **left out rather than selected and
  silently passing** — a run reporting "all rules satisfied" while a rule was
  never configured is worse than one that says so.
- `Offence` (`core/src/reporting/offence.rs`) is the single currency. Every rule reports in it,
  so the report is one table rather than a section per rule.
- `SourceFile` (`core/src/source/source_file.rs`) normalises once so no rule has to: a
  trailing carriage return and a leading byte order mark are stripped. Without
  that, every file on a Windows checkout fails a rule that is really about
  content, and never fails on the maintainer's machine.
- `Runner` (`core/src/runner.rs`) is the run: built over the core's five ports,
  and the tool, it reads an `Invocation` -- what the command line asked -- and returns the
  verdict and what the run has to say. It does not print.

A rule's expected values are **data, not constants**. The header differs by
repository — MIT here, Apache 2.0 in the etheram repositories — and a rule that
hardcoded one would be right for exactly one codebase.

## Technology-free core

`core` and the three rules crates touch no technology -- no cargo, file system,
process, environment, argument parsing, serialisation or stdout -- so mutation
testing them needs nothing but their own tests, which run in under a tenth of a
second. `.cargo/mutants.toml` scopes cargo-mutants to `core/src` and
`rules/*/src`, each mutant tested by its own crate's tests only.

Whatever technology core needs is a port: a trait beside what it serves --
`SourceTree` in `source/`, `WorkspaceReader` and `ConfigSource` in
`settings/`, `BaselineStore` in `settings/adoption/`, `ReportRenderer` in
`reporting/` -- the records it speaks in beside their users
(`settings/invocation.rs`, `settings/workspace_description.rs`,
`reporting/run_report.rs`), an in-memory fake for core's tests in
`core/tests/support/`, and the real adapter in `cli/src/system/` (the JSON
renderer in `cli/src/reporting/`), composed in `cli`'s `EntryPoint`. A new need
is the same three pieces: trait, fake, adapter. Paths in core are
`SourcePath`s, text whose only separator is `/`; `cli`'s `PortablePath`
converts at the edge, and a path that is not UTF-8 fails the run rather than
being judged under a lossy name. core's failures are typed (`RunFailure` and the
failures it wraps) and keep their causes, so `cli`'s `main` prints the same
chain anyhow always printed.

## Exit codes

| code | meaning |
|---|---|
| `0` | every rule satisfied |
| `1` | could not run — bad manifest, unknown package, unreadable source |
| `2` | at least one rule broken |

`2` is kept distinct from `1` deliberately. A wrapper that treats every non-zero
code alike cannot tell "your code has a problem" from "I could not read your
code", and the second silently passing is how a gate stops meaning anything.

`Runner::run` returns a `RunOutcome` rather than calling `exit`, which is the
only reason the end-to-end path is reachable from a test. `EntryPoint::exit_code`
decides the code, and each `tools/*/src/main.rs` hands it to the process.

A named package that does not exist is an **error**, not an empty result. A typo
in a gate script would otherwise scan nothing and report success.

## Publishing

Eight crates publish. Each command publishes as `cargo-<tool>` so cargo resolves
`cargo <tool>`, matching `cargo-crap4rust`, `cargo-twin4rust`,
`cargo-iceberg4rust` and `cargo-dry4rust`; each depends on `stern4rust-cli`, the
shell, and its rules crate, both over `stern4rust-core`, the engine, whose
library is `stern4rust`. A release publishes the engine first, then the rules
crates and the shell, then the commands (`cargo publish --workspace` orders
them), and every repository's
`cargo install cargo-stern4rust` keeps working, the package name unchanged.

`EntryPoint` strips the repeated subcommand name that cargo inserts as
`argv[1]`; running the binary directly does not repeat it, so the strip is
conditional, and it strips the tool's own name only. It is also positional —
dropping every occurrence would swallow `--package stern4rust`. `Args::without_cargo_subcommand`, in
`cli/src/invocation/args.rs`, owns that rule and both properties are tested.

Before publishing, `cargo publish --workspace --dry-run` must succeed.

## Orthogonality, trait surface and cognitive complexity

**When changing productive code, always maximize orthogonality and testable surface through traits, and minimize cognitive complexity.**

Specifically:
- prefer extracting behavior behind traits so individual pieces can be tested and swapped independently
- prefer small, focused methods with a single responsibility over large methods with many branches
- prefer named structs with methods over free functions operating on external state
- when `crap4rust` or a reviewer flags a function as too complex, reduce it by extracting internal structs with methods and adding integration coverage — not by extracting standalone helper functions
- never increase cognitive complexity to pass a test; find the root cause and fix it there
- make constructors depend on traits, not directly on concrete implementations
- ALL dependencies are injected through the SINGLE constructor and stored in the struct

## User coding standards

- one struct per file
- no unnecessary comments in code
- unit tests are not allowed. Only integration tests are
- consolidate scattered functions inside structs as appropriate
- no `&mut` input parameters; prefer return values
- only use `pub mod` in `mod.rs` and `lib.rs`
- split test files so there is one test file per source file, named `<source file name>_tests.rs`
- in `all_tests.rs`, reference test files one by one without `#[path = ...]`
- apply AAA (`Arrange`, `Act`, `Assert`) structure to tests with blank-line separation between the three sections
- use `// Arrange & Act` if there is no separate `Arrange`
- use `// Act & Assert` if there is no separate `Act`
- use `// Arrange & Act & Assert` if none of the three is separate
- a test may hold several `Act`/`Assert` pairs after its `Arrange`
- a marker may carry trailing prose after `--`, `:` or `.`
- add the repository copyright and license header to every Rust source file
- tests should be named as follows `<method under test>_<test description>_<result>`
- do not use fully qualified paths; use `use` imports instead
