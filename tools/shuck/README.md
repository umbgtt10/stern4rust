# shuck4rust

A cargo subcommand that holds a Rust workspace's tests to their house rules --
how each test is written, and what calls each public item -- and names every
file that breaks one.

It is one of three commands on one engine, from one repository:
[`cargo-stern4rust`](https://crates.io/crates/cargo-stern4rust) judges the shape
and the style of a workspace,
[`cargo-grout4rust`](https://crates.io/crates/cargo-grout4rust) its design, and
`cargo-shuck4rust` its tests and their reach. They take the same arguments,
report the same way and exit with the same codes, and each is configured in a
file of its own. The [stern4rust
README](https://github.com/umbgtt10/stern4rust#readme) is the manual for all
three -- the flags, `--fix`, baselines, the report, `--format json` and the exit
codes; this page is shuck4rust's own: what it reads, and the rules it holds. See
[ADR-ThreeToolsOneEngine](https://github.com/umbgtt10/stern4rust/blob/main/docs/ADRs/ADR-ThreeToolsOneEngine.md).

> **Status: seven rules**, gated: shuck4rust runs against its own repository on
> every build.

## Install

```bash
cargo install cargo-shuck4rust
```

## Use

```bash
cargo shuck4rust
cargo shuck4rust --manifest-path path/to/Cargo.toml --package a --package b
cargo shuck4rust --format json
cargo shuck4rust --fix
cargo shuck4rust --rules
```

Every flag of `cargo stern4rust` but `--header-file`, which is stern4rust's.
`--fix` repairs `test-file-structure` -- item order, section order and blank
lines -- and reports what is left.

| code | meaning |
|---|---|
| `0` | every rule satisfied |
| `1` | the tool could not run -- bad manifest, unknown package, a setting it does not read |
| `2` | at least one rule was broken |

## `shuck4rust.toml`

Beside the manifest, with the keys every tool of the three reads --
`baseline`, `offence-threshold`, `rules`, `skip`, `exclude` and
`[package.<name>]` sections -- and none of its own:

```toml
[package.chaos]
skip = ["timeless-tests"]
```

A run discovers `shuck4rust-baseline.json` beside the manifest, as stern4rust
discovers its own. A setting another tool reads -- `header-file`, `data-traits`,
`max-files-per-directory`, `max-subfolders-per-directory` -- is refused, naming
whose it is, rather than ignored: a key that silently did nothing would look
exactly like one that worked.

## The rules

Each rule is independent, names itself in the report, and can be pointed at a
whole workspace or one package. Every one has an ADR recording why it exists,
what was rejected, and what it does **not** catch; the full reference is
[SHUCK4RUST_RULES.md](https://github.com/umbgtt10/stern4rust/blob/main/docs/SHUCK4RUST_RULES.md).

`readable-source`, the engine's, runs in every tool: a file a tool cannot read
or parse is reported under it by whichever tool met it, so no tool passes a file
it never judged. See [its
section](https://github.com/umbgtt10/stern4rust#readable-source) in the
stern4rust README.

### `public-or-private`

An item is `pub` or private, a method included. `pub(crate)`, `pub(super)`,
`pub(self)` and `pub(in ...)` are each reported at the item's name: a third
state between the gates, not private to the file, and out of reach of a test in
`tests/`. It judges methods, types, traits, functions, statics, modules and
imports alike. A file's top-level constants, a struct's fields and the rest of
`lib.rs` and `mod.rs` are left to `shared-constants`, `records-and-objects` and
`module-registry`, which judge them already.

A type's correction, like any other item's, depends on whether another file
under `src/` names it: *make it `pub` and give it tests*, or *make it private*.
A method's reads the package's call sites, matched on name and arity as
`tested-public-api` matches them: *make it private* where no other file calls the
method, *make it `pub` and give it a test* where one does, and where the type's
impl is spread over files, `implemented-in-one-file` -- the restriction being what
the spread needs. Trait impls carry no visibility of their own; `tests/` is
exempt. [R025](https://github.com/umbgtt10/stern4rust/blob/main/docs/ADRs/R025-ADR-PublicOrPrivateRule.md)

### `arrange-act-assert`

A test reads `Arrange`, then one or more `Act`/`Assert` pairs, with a blank line
between the sections. The merged forms `// Arrange & Act`, `// Act & Assert` and
`// Arrange & Act & Assert` expand to the same sequence, so one check covers
every shape — and rejects an Act with no Assert, an Assert with no Act, and an
Arrange dropped rather than merged.

A marker may carry trailing prose after `--`, `:` or `.`, and comment lines
above a marker are folded into it, so a documented section is not a spacing
offence.

The markers are comments, which `syn` discards, so this rule reads lines — and
skips every line a string literal occupies. Without that it reports the
Rust-in-a-raw-string fixtures this tool's own tests are built from.
[R017](https://github.com/umbgtt10/stern4rust/blob/main/docs/ADRs/R017-ADR-ArrangeActAssertRule.md)

### `test-file-structure`

A test file reads top to bottom in one order: header, imports, constants,
helpers, tests. Each group is alphabetical; imports and constants run together
and helpers and tests are separated by exactly one blank line. The split is
between lists and bodies: a run of one-line declarations is read by scanning
down a column, where a blank line between entries only doubles the height of
the list.

The packing is per section rather than per constant, so a multi-line constant
is packed against its neighbour like any other and a constant introduced by a
comment has that comment run on from the constant above.
[R002](https://github.com/umbgtt10/stern4rust/blob/main/docs/ADRs/R002-ADR-TestFileStructureRule.md) records what that costs.

```rust
#[test]
fn poll_with_an_empty_queue_returns_nothing() {
    // Arrange
    let queue = Queue::new();

    // Act
    let polled = queue.poll();

    // Assert
    assert!(polled.is_none());
}
```

Order is what makes a test file skimmable without reading it. Once a constant
sits below a helper, the file has no shape and every later addition goes
wherever the last one happened to end.
[R002](https://github.com/umbgtt10/stern4rust/blob/main/docs/ADRs/R002-ADR-TestFileStructureRule.md)

### `test-naming`

A test's name has at least three underscore-separated parts, following
`<method>_<conditions>_<result>`. `cargo test` prints names, not bodies, and
`scores_good` says nothing about what broke.

The rule reads the name and nothing else, which is a deliberate retreat. Three
earlier versions tried to verify the leading part was the method actually under
test — in the body, through the test file's helpers, then against the mirrored
source file. Measured across 1559 tests, all three accused correct code: derived
operators call no named function, and `from_str` on a `#[derive(ValueEnum)]`
enum is a `fn` nowhere. 592 offences became 5.
[R012](https://github.com/umbgtt10/stern4rust/blob/main/docs/ADRs/R012-ADR-TestNamingRule.md)

### `tested-public-api`

Every public entry point declared in `src/` is called by at least one test — a
free `pub fn` or a `pub fn` in an inherent impl. Traits are not counted, on
either side: an implementing method is reached through the trait rather than
named, and a declared one has no behaviour behind it to test.

The question `test-naming` gave up on, asked from the other end: starting from
the declaration needs no guess about intent. Matched on name and arity, so the
rule under-reports rather than accusing tested code. Call sites are gathered
from macro token streams too, since a test's assertion lives in `assert!` and
never becomes syntax.

It found six printer builders shipped untested in 0.4.0.
[R013](https://github.com/umbgtt10/stern4rust/blob/main/docs/ADRs/R013-ADR-TestedPublicApiRule.md)

### `behaviour-tests`

A test that names a record of its package exercises some behaviour of the package. One that calls nothing but the
record's accessors and derived traits tests the compiler -- that a derived `Default` gives zeros, that a clone equals
its original -- and its check belongs in the test of the code that uses the record. A type writing a trait method by
hand, a `fmt` or a `from_str`, is not a record here, and a macro the rule cannot see into counts as behaviour, so a
test is never accused on a guess. twin4rust asks the same question per file.
[R040](https://github.com/umbgtt10/stern4rust/blob/main/docs/ADRs/R040-ADR-BehaviourTestsRule.md)

### `timeless-tests`

A test reads no clock and waits on no timer. In `tests/`, `benches/` and the
`#[cfg(test)]` modules of `src/`, a function -- test or helper -- calling
`Instant::now`, `SystemTime::now` or their `chrono` and `time` kin, reading
`elapsed()` off one, sleeping, racing a `timeout`, or drawing from a generator
nobody seeded is reported once, at its name, naming the first call. Calls are
resolved through the file's imports, so a helper of the file's own called
`sleep` is not Tokio's; a string spelling a clock is data.

A test whose verdict depends on how fast the machine is measures the machine:
`slotgate`'s four half-second sleeps took 8.7 seconds on a slow Windows runner
and failed a change that only reordered functions. The way out is to wait for
the event itself -- a channel, a barrier, a rendezvous --, run on Tokio's paused
clock (`#[tokio::test(start_paused = true)]`, which lets `tokio::time` through),
or drive a clock injected into the code under test. A harness whose subject is
real time skips the rule by name.
[R033](https://github.com/umbgtt10/stern4rust/blob/main/docs/ADRs/R033-ADR-TimelessTestsRule.md)

## This library is not a public API

Depend on the binary. What is promised is the command: its exit codes and its
`--format json` report. See
[ADR-LibrarySurfaceIsNotAnApi](https://github.com/umbgtt10/stern4rust/blob/main/docs/ADRs/ADR-LibrarySurfaceIsNotAnApi.md).

## Licence

MIT -- see [LICENSE](https://github.com/umbgtt10/stern4rust/blob/main/LICENSE).
