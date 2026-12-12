# Three tools on one engine: stern4rust, grout4rust and shuck4rust

Status: **built and released in 0.28.0, but S3** (2026-12-12). The owner agreed D1 to D6 as
recommended and asked for the split unattended: three tools, behaviour unchanged, each configured on its own,
released on crates.io. S1, S2 and S4 to S7 are built; S3 -- each family's rules in a crate of its own (D1 b) -- is
built on the branch `tool-split-crates` and held for the owner, because two of the engine's test files exercise the
real tools (see [OPEN_POINTS.md](OPEN_POINTS.md)). The decision record is
[ADR-ThreeToolsOneEngine](ADRs/ADR-ThreeToolsOneEngine.md).

## Why

The owner's word, 2026-12-12: stern4rust "has become far too big", to be decomposed "into 2 or more different tools
without losing functionalities". The rule set was meant to stop at fifteen to twenty and holds forty; and the
measured cost of one tool holding all forty is not its parse but everything that rides with it:

- **One release unit.** Every rule change releases the whole tool, and every repository in the family upgrades and
  re-baselines for it: forty releases in 249 commits.
- **One report.** A red stern4rust in a consumer's stage 2 is any of forty rules, about layout, style, design or tests
  alike.
- **One mixed folder.** `rules/source/` holds twenty rules, style and design together; the rules that interact --
  `constructor-injection` and `injected-dependencies`, `tested-public-api` and `public-or-private` -- sit in one
  bag with nineteen that never touch them.

The parse is not the problem: the engine is about 40% of the code, and every rule needs it. It stays one, shared.

## Decided (the owner, 2026-12-12)

- **One repository, three commands, one engine.** `cargo-stern4rust` keeps the shape and the style of a workspace;
  **`cargo-grout4rust`** takes its design -- how a dependency comes in, what a type lets out (the owner's choice:
  "Seam is a well established software engineering term. Grout is stickier, though. And memorable."); and
  **`cargo-shuck4rust`** takes its tests and their reach -- how tests are written, and who calls each public item (the
  owner's pick of shuck, bunk and flimflam). They share the engine, `stern4rust-core`. Every name is free on
  crates.io (checked 2026-12-12), and so are those this plan adds: `stern4rust-cli`, `stern4rust-rules`,
  `grout4rust-rules`, `shuck4rust-rules`.
- **The split first, then the new rule**: a public item that tests call and nothing else in the workspace does --
  tested, not integrated -- designed after the split, in shuck4rust.
- **Running the gates in parallel is parked**, and with it whether a tool or its consumer should own the switch.

## The families

Every rule keeps its name, its ADR number and its behaviour; only the command that runs it changes.

| tool | rules |
|---|---|
| **stern4rust** -- shape and style (21) | R001 `header`, R003 `tests-layout`, R004 `readable-source`, R005 `test-free-source`, R006 `module-registry`, R008 `imported-paths`, R009 `registry-completeness`, R010 `directory-file-count`, R011 `directory-subfolder-count`, R015 `test-file-name-postfix`, R016 `paired-test-file`, R018 `declared-by-name`, R019 `ordered-imports`, R020 `spdx-matches-manifest`, R021 `workspace-dependencies`, R023 `named-subject`, R027 `ordered-impl-functions`, R029 `distinct-tuple-elements`, R031 `leading-constants`, R032 `shared-constants`, R039 `distinct-dev-dependencies` |
| **grout4rust** -- design (12) | R007 `single-implemented-type`, R014 `pure-traits`, R022 `returned-mutations`, R024 `owned-functions`, R026 `implemented-in-one-file`, R028 `immutable-returns`, R030 `typed-errors`, R034 `injected-time`, R035 `records-and-objects`, R037 `record-home`, R038 `injected-dependencies`, R041 `constructor-injection` |
| **shuck4rust** -- tests and reach (7) | R002 `test-file-structure` (and `--fix`), R012 `test-naming`, R013 `tested-public-api`, R017 `arrange-act-assert`, R025 `public-or-private`, R033 `timeless-tests`, R040 `behaviour-tests` -- and, after the split, the new rule |

## What the code says (measured 2026-12-12, `main` at `d3ac6f4`)

`core` holds about 18,900 lines of source and 29,800 of tests; `cli` about 1,200 of source. Each engine file was
given to the tool whose rules alone reach it (by module references, transitively), and the rest kept shared:

| | rules | rule code | engine only it uses | source | tests |
|---|---|---|---|---|---|
| shared engine -- parser, model, settings, baselines, reporting, runner, rewriters | -- | -- | -- | ~7,500 (95 files) | ~11,950 |
| stern4rust | 21 | ~2,840 | ~1,270 | ~4,100 | ~6,700 |
| grout4rust | 12 | ~2,420 | ~2,100 (the dependency analysis) | ~4,500 | ~7,100 |
| shuck4rust | 7 | ~1,270 | ~1,270 (call sites, entry points, restricted items, the test-file parser) | ~2,550 | ~3,950 |

The attribution is by module name, so a few hundred lines may move either way, mostly out of the shared engine.
One run over `etheram-ibft` (1,820 files) takes 12 s and 574 MB: three tools parsing apart would take about 36 s.

## The shape

```
stern4rust/                         (this repository)
  core/    stern4rust-core          the engine: technology-free, no rules
  rules/   stern4rust-rules         21 rules, technology-free     \
           grout4rust-rules         12 rules, technology-free      > D1
           shuck4rust-rules         7 rules, technology-free      /
  cli/     stern4rust-cli           the shared shell: arguments, the entry point over a catalog, reports, adapters
  tools/   cargo-stern4rust         its command: its catalog, its config file, its baseline
           cargo-grout4rust
           cargo-shuck4rust
  xtask/                            the gates, over all of it
```

The engine keeps `#![no_std]`, `#![forbid(unsafe_code)]` and its four dependencies; so does each rules crate, under
the same technology-free gate. Every rule still sees one `SourceFile` and answers in `Offence`s: the `Rule` seam,
`RuleCatalog`, `Offence`, the baselines and the report are the engine's, as they are today.

## Decisions for the owner

| # | the decision | recommended |
|---|---|---|
| D1 | **Where the rules live.** (a) Inside the engine, by family folder: five crates, and a rule change still releases the engine. (b) A technology-free rules crate per tool: eight crates, and a tool releases alone. | (b), reached through (a): slice S1 groups the families inside `core`, behaviour unchanged, and S3 lifts each out |
| D2 | **The shared shell published as a library**, `stern4rust-cli`: three separately installed commands cannot share code any other way | yes |
| D3 | **Versions**: one for every crate, as `core` and `cli` share one today -- or one per tool, each pinning the engine and the shell exactly | one per tool; `ADR-LibrarySurfaceIsNotAnApi` stands for anyone outside this repository |
| D4 | **Configuration and baselines**: one config file and one baseline per tool (`grout4rust.toml`, `shuck4rust.toml`, theirs). Today's keys divide cleanly: `header-file`, `max-files-per-directory` and `max-subfolders-per-directory` are stern4rust's, `data-traits` grout4rust's, and `baseline`, `offence-threshold`, `rules`, `skip`, `exclude` and `packages` every tool's. What the runner works out from the workspace follows its rules: value markers and dependency holders grout4rust's, name readers both stern4rust's (`shared-constants`) and grout4rust's (`record-home`) | one of each per tool |
| D5 | **The cut**: in one coordinated round -- stern4rust drops nineteen rules in the release the two new tools first ship -- or through a transition release in which stern4rust still runs all forty and names the nineteen that have moved | the coordinated round: every consumer is one of the family's own repositories |
| D6 | **The documents**: `RULES.md` becomes one rules document per tool; the ADRs keep their numbers, R001 to R041, and a new rule takes the next | yes |

## Slices

Each slice one commit, gated (`just stage1`, `just stage2`); behaviour unchanged through S3 -- the same forty rules,
the same report, the same baselines -- the cut at S4.

1. **S0 the record.** This plan; the ADR the decisions make, once taken.
2. **S1 families inside `core`.** `core/src/rules/` regrouped by tool -- `stern/`, `grout/`, `shuck/`, each in folders
   `directory-file-count` admits -- with a catalog per family, `RuleCatalog::all` their union; the tests mirrored; the
   rules documents grouped likewise.
3. **S2 the shared shell.** `cli`'s library becomes its own package, `stern4rust-cli`, its entry point taking a
   catalog, a config file's name and a baseline's; `cargo-stern4rust` a command over it.
4. **S3 the rules out of the engine** (D1 (b)): each family's rules, and the engine files only it reaches, into its
   rules crate; the technology-free gate over all four; crap4rust, twin4rust and iceberg4rust over every published
   crate; dry4rust over all of them in one run, as today.
5. **S4 grout4rust.** Its command, config file, baseline, README and rules document; stern4rust stops running the
   twelve. The cut, for consumers (D5).
6. **S5 shuck4rust.** Likewise for its seven.
7. **S6 the own-rules gate**: this repository holds itself to all three tools, each built from the checkout.
8. **S7 the releases**, at the owner's word.

## Outside this repository (each at the owner's word)

- **serge4rust**: a gate for each new command beside `SternGate`, released.
- **Every consumer's stage 2**: the two new gates; `data-traits`, where a consumer sets it, moved from
  `stern4rust.toml` to `grout4rust.toml`, and a `grout4rust.toml` and a `shuck4rust.toml` carrying the shared keys it
  sets; each baseline split by the rule its entries name -- a consumer's `stern4rust` baseline entry for
  `constructor-injection` moves to its `grout4rust` one.
