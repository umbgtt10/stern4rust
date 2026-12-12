# ADR-ThreeToolsOneEngine

- **Status:** Accepted
- **Date:** 2026-12-12

## Context

stern4rust held forty rules in one command. The set was meant to stop at
fifteen to twenty, and the cost of one tool holding all forty was not its parse
but everything that rode with it:

- **One release unit.** Every rule change released the whole tool, and every
  repository in the family upgraded and re-baselined for it: forty releases in
  249 commits.
- **One report.** A red stern4rust in a consumer's stage 2 was any of forty
  rules -- layout, style, design or tests alike.
- **One mixed folder.** `rules/source/` held twenty rules, style and design
  together; the rules that interact -- `constructor-injection` and
  `injected-dependencies`, `tested-public-api` and `public-or-private` -- sat in
  one bag with nineteen that never touch them.

The owner's word, 2026-12-12: the tool "has become far too big", to be
decomposed "into 2 or more different tools without losing functionalities". The
plan and its decisions are in
[TOOL_SPLIT.md](../history/%5BIMPLEMENTED%5D%20TOOL_SPLIT.md).

## Decision

**Three commands on one engine, in one repository.**

| command | judges | rules |
|---|---|---|
| `cargo-stern4rust` | the shape and the style of a workspace: its layout, its manifests, its headers, how its source reads | 21 |
| `cargo-grout4rust` | its design: how a dependency comes in, and what a type lets out | 12 |
| `cargo-shuck4rust` | its tests and their reach: how each test is written, and what calls each public item | 7 |

Every rule keeps its name, its ADR number and its behaviour; only the command
that runs it changed. `readable-source` is the engine's, and every tool runs
it: the engine reports a file it cannot read under that rule, whichever tool
met it, so no tool can pass a file it never judged.

**The engine takes a `Tool`.** The runner, the reports and the shell took
stern4rust's name, config file, baseline, fixers and rules from statics. They
take them from a `Tool` -- its name and version, its config file and baseline,
the settings only it reads, its fixers, its preconditions, and a `RuleSet` it
builds over the workspace -- injected through `Runner::new` and
`EntryPoint::new`. What a rule needs from the whole workspace -- the names each
file reads, the marker traits, the types that hold a dependency -- is the
tool's to work out, so the engine never looks inside it.

**Each tool is configured on its own.** A tool reads `<tool>.toml` beside the
manifest and discovers `<tool>-baseline.json` there. The keys every tool shares
are every tool's: `baseline`, `offence-threshold`, `rules`, `skip`, `exclude`
and `[package.<name>]`. Four settings belong to one tool: `header-file`,
`max-files-per-directory` and `max-subfolders-per-directory` to stern4rust,
`data-traits` to grout4rust. A setting written for another tool -- in the file,
in a package section, or as `--header-file` -- is refused, naming whose it is,
rather than ignored: a key that silently did nothing would look exactly like one
that worked.

**Each tool's rules in a crate of its own** (0.29.0). `stern4rust-rules`,
`grout4rust-rules` and `shuck4rust-rules` each hold a family's rules, its rule
set and tool, its fixers and the engine code only that family reaches -- grout's
dependency analysis, shuck's call sites and test-file parser, stern's registry
and constant layout readers. The engine, `stern4rust-core`, keeps what every
tool runs on: the runner, settings, baselines, reporting, `readable-source` and
the analysis two or more families share. No engine file depends on a family's
and no family on another's; each crate is `no_std` and free of technology,
under the same gate as the engine. A rule change releases its tool alone.

0.28.0 shipped the three tools with every rule still in the engine; the move
waited on one thing, the owner's word on two engine test files that exercised
the real tools, which the engine can no longer reach. The owner chose to
restate them at the layer that owns them: the runner's tests run a probe tool
whose rules report what the runner handed them, and what a real rule makes of
it -- a marker trait or a dependency holder another member declares -- is
tested in that rule's tool; the invariants over every rule's explanation run in
each family's crate, over its rules.

**One shell, published as a library.** `stern4rust-cli` holds what the three
commands share -- the arguments, the entry point over a tool, TOML, JSON and
the real file system -- and each command is a `main` that hands it a tool.
Three separately installed commands cannot share code any other way.

**Versions per tool.** stern4rust, its engine and its shell go on from 0.27;
grout4rust and shuck4rust started at 0.1.0. A rules crate carries its tool's
version, and every crate pins the engine, the shell and its rules crate
exactly: a command runs what it was built and tested with.
[ADR-LibrarySurfaceIsNotAnApi](ADR-LibrarySurfaceIsNotAnApi.md) stands for
every library here: what is promised is each command's exit codes and JSON
report.

## Forcing constraints / Evidence

**Behaviour unchanged, measured.** The JSON report of 0.27.1 was recorded over
every repository on the owner's machine that carries a `stern4rust.toml` --
26 besides this one -- against an empty baseline and against its own. Each
repository's configuration was then split by rule family, as its owner will
split it, and the three new commands run over the same trees:

- **Raw:** the union of the three reports is the old report, offence for offence
  and field for field -- 1,332 offences across seven repositories, none in the
  other nineteen -- with the same rules applied, skipped and unconfigured in
  every package, the same files scanned by each tool and the same exit codes.
- **Gated:** with each repository's baseline split by the rule its entries
  name, the offences kept, baselined and stale across the three sum to the old
  run's in all seven repositories that carry a baseline.

The seam itself was first put in with the forty rules behind one tool, and the
JSON report then was byte-identical over the 26, as were the text report, the
rule listing, `--help`, `--version` and the failures tried. The move of each
family to its crate, and the tidying of each crate's folders after it, left
every report of the three tools over the 26 -- 78 in all -- its stderr and its
exit code byte-identical to 0.28.1's.

**Two messages changed, on purpose.** "no rules are configured" names
`--header-file` only for stern4rust, the one tool it can enable a rule for; and
every failure, report heading and rule listing names the tool that said it.

## Consequences

- A consumer's stage 2 gains two gates, and its configuration and baseline are
  split by family: a `stern4rust.toml` entry skipping `injected-time` moves to
  `grout4rust.toml`, a `stern4rust-baseline.json` entry for
  `constructor-injection` to `grout4rust-baseline.json`. stern4rust refuses the
  rules it no longer has by name, as any unknown rule.
- A rule change releases one tool, not three, and a red gate names the family it
  belongs to.
- Three tools parse a workspace three times, and each does only its own
  family's work. Measured over a copy of `etheram-ibft`, 1,820 files, against
  an empty baseline: 0.27.1 took 12.0 s; stern4rust takes 2.9 s, grout4rust
  6.2 s and shuck4rust 4.2 s -- 13.3 s one after another, 6.2 s side by side.
  Running them side by side is the consumer's to decide; whether a tool should
  offer it is parked.

## Rejected alternatives

- **Two tools.** Tests and design are separate questions with separate
  audiences; a second tool holding both would be the same bag, smaller.
- **A transition release in which stern4rust still runs all forty.** Every
  consumer is one of this family's own repositories, so the cut is made in one
  coordinated round rather than carried.
- **The rules inside the engine for good.** Fewer crates, but a rule change
  would always release the engine. Where they were in 0.28.
- **The engine's tests over the real tools,** through path-only
  dev-dependencies on the three rules crates: the engine's tests would compile
  every rule, and this repository's own `workspace-dependencies` would have to
  stand down for `core`.
