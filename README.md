# stern4rust

A cargo subcommand that holds a Rust workspace to its house coding rules and
names every file that breaks one.

It is in the same family as
[`cargo-crap4rust`](https://crates.io/crates/cargo-crap4rust),
[`cargo-twin4rust`](https://crates.io/crates/cargo-twin4rust),
[`cargo-iceberg4rust`](https://crates.io/crates/cargo-iceberg4rust) and
[`cargo-dry4rust`](https://crates.io/crates/cargo-dry4rust), and shares
their character: it measures what it can state precisely, it is opinionated
about what good looks like, and it fails the build rather than warning.

The rules it checks are conventions, not correctness. `rustc` and `clippy`
already own correctness. These are the things a reviewer would otherwise have to
say by hand, every time, forever — and the ones that quietly stop being true
across a codebase the moment nobody is checking.

> **Status: forty rules.** The set below is what is implemented and
> gated. `stern4rust` runs against its own tree on every build, so a rule that
> would fail this repository cannot be merged into it.

## This library is not a public API

Depend on the binary. Module paths and signatures in the `stern4rust` library,
published as `stern4rust-core`, and in `stern4rust_cli` may move in any release
— everything is `pub` only because this repository forbids unit tests, so
integration tests must reach it from outside. What is promised is the command:
its exit codes and its `--format json` report. See
[ADR-LibrarySurfaceIsNotAnApi](docs/ADRs/ADR-LibrarySurfaceIsNotAnApi.md).

## Install

```bash
cargo install cargo-stern4rust
```

## Development

```sh
just stage1
just stage2
```

Both must be green before a change is complete, and both run the same way on
Windows, Linux and macOS. Stage 1 is formatting, clippy and tests — cargo
built-ins only, so it works on a fresh checkout with none of the tools below
installed. Stage 2 is `cargo xtask stage2`, which runs, in order: the
**technology-free core** gate (the core depends on globset, proc-macro2, quote
and syn alone, is `no_std` and reaches no file system, process, environment or
stdout), **own rules**, `cargo shear` (every declared dependency used),
`cargo dry4rust` (no duplication beyond `dry4rust-baseline.json`),
`cargo crap4rust` (complexity against coverage), `cargo twin4rust` (every source
file has a mirrored test file), `cargo iceberg4rust` (file risk) and
`cargo deny` (no advisory, refused licence or foreign source among the
dependencies). Every gate but the own rules comes from
[`serge4rust`](https://crates.io/crates/serge4rust), the family's gates as a
library; `xtask` configures them and holds the own-rules gate.

The own-rules gate runs this tool against itself, built from source rather than
from an install. A tool that enforces a rule it does not satisfy is not worth
installing — and a rule this checkout breaks is a rule it is about to publish.
It covers all three workspace members, so `xtask` is held to the rules it exists
to enforce.

The repository is a workspace: `core/` is the rules, the technology-free crate
`stern4rust-core`; `cli/` is the command, `cargo-stern4rust`, with the adapters
the core reaches the machine through; `xtask/` runs the gates. Mutation testing
(`.cargo/mutants.toml`) is scoped to the core and its own tests.

Everything the two stages need, none of which ships with cargo:

| Tool | Install | Needed by |
|---|---|---|
| [`just`](https://github.com/casey/just) | `cargo install just` | both stages |
| [`cargo-llvm-cov`](https://github.com/taiki-e/cargo-llvm-cov) | `cargo install cargo-llvm-cov` | stage 2 |
| `llvm-tools` rustup component | `rustup component add llvm-tools` | stage 2 |
| `cargo-dry4rust` | `cargo install cargo-dry4rust` | stage 2 |
| `cargo-crap4rust` | `cargo install cargo-crap4rust` | stage 2 |
| `cargo-twin4rust` | `cargo install cargo-twin4rust` | stage 2 |
| `cargo-iceberg4rust` | `cargo install cargo-iceberg4rust` | stage 2 |
| [`cargo-shear`](https://github.com/Boshen/cargo-shear) | `cargo install --locked cargo-shear --version 1.14.0` | stage 2 |
| [`cargo-deny`](https://github.com/EmbarkStudios/cargo-deny) | `cargo install --locked cargo-deny --version 0.20.2` | stage 2 |

`cargo-stern4rust` itself is deliberately absent — the gate builds it from your
checkout.

CI (`.github/workflows/ci.yml`) runs both stages on Ubuntu, Windows and macOS
for every pull request and every push to `main`.

## Use

```bash
cargo stern4rust
cargo stern4rust --header-file docs/header.txt
cargo stern4rust --manifest-path path/to/Cargo.toml --package a --package b
cargo stern4rust --format json
```

| flag | meaning |
|---|---|
| `--manifest-path <PATH>` | workspace manifest to analyse; defaults to the one in the current directory |
| `--package <NAME>` | restrict to these packages; repeatable. Omit to take the manifest's own package |
| `--header-file <PATH>` | the header every `.rs` file must open with. Without it the header rule does not run, and the report names it as not applied |
| `--format <text\|json>` | `text` (default) is the table below; `json` is the same run as a document |
| `--offence-threshold <N>` | how many offences the report prints. Default `100`, `0` for all. The cap is on what is *shown*, never on what is counted |
| `--rules` | list every rule with what it wants, a scrap of source that breaks it and the same scrap put right, then exit without scanning. Honours `--format` |
| `--rule <NAME>` | apply only these rules; repeatable. Omit to apply every rule |
| `--skip <NAME>` | do not apply these rules; repeatable. Subtracted from whatever `--rule` selected |
| `--fix` | repair what can be repaired mechanically, then report what is left. `test-file-structure`, `leading-constants` and `ordered-impl-functions` are fixable today |
| `--baseline <PATH>` | offences recorded here are not reported and do not fail the run; the suppressed count is always in the summary |
| `--write-baseline` | record the current offences and exit clean, instead of judging against them |
| `--exclude <GLOB>` | keep these paths out of the run; repeatable, matched against the package-relative path. Every pattern is named in the report with how many files it removed, including zero |

Only `target/` and `.git/` are skipped by default. Everything else under the
package is judged, including a nested package with its own `Cargo.toml` — a
linter that quietly declines to look at part of a tree is the silence this tool
exists to refuse. Sample code a tool analyses belongs beside the package rather
than inside it; see
[ADR-WalkEveryFileInThePackage](docs/ADRs/ADR-WalkEveryFileInThePackage.md).

`--exclude` covers the tree that genuinely cannot move, and is not a silent
skip: every pattern is named in the report with the files it removed, and one
that matched **nothing** is called out so a dead exclusion can be deleted rather
than trusted.

```text
  excluded: tests/** (31 files), nothing_here/** (0 files)
  matched nothing: nothing_here/** -- delete the pattern or correct it

summary: files_scanned=36 files_excluded=31 offences=8 ...
```

See [ADR-ExclusionsAreCounted](docs/ADRs/ADR-ExclusionsAreCounted.md).

## `--rules`

The question a first run raises is not which rules exist -- the report names
them -- but what a given one actually wants. `--rules` answers it without a
codebase to ask against:

```
cargo stern4rust --rules
```

Each rule gets a line saying what it wants, a scrap of source that breaks it,
and the same scrap put right:

```
pure-traits
  A trait declares; it does not implement.

  breaks:
      trait Store {
          fn commit(&self) -> bool {
              true
          }
      }

  instead:
      trait Store {
          fn commit(&self) -> bool;
      }
```

Nothing is scanned and nothing is judged, so it works in a checkout with no
manifest worth reading and cannot fail the way a run can.

It honours `--format`, so `--rules --format json` is the same listing as data
for an agent that would rather not parse indentation:

```json
{
  "rules": [
    {
      "name": "pure-traits",
      "summary": "A trait declares; it does not implement.",
      "breaks": "trait Store {\n    fn commit(&self) -> bool {\n        true\n    }\n}",
      "instead": "trait Store {\n    fn commit(&self) -> bool;\n}"
    }
  ]
}
```

Every rule the registry can hold is listed, including the two that stay out of
an ordinary run until something configures them -- `header` until it is told
what the header says, and `spdx-matches-manifest` until a manifest declares a
licence. A listing missing a rule reads as a tool that does not have it.

## `--fix`

```bash
cargo stern4rust --fix
```

Repairs `test-file-structure` offences — item order, section order, blank lines
— `leading-constants` offences, moving a source file's misplaced constants up
to its imports, and `ordered-impl-functions` offences, reordering an inherent
impl block's members; then it reports everything it could not repair,
unchanged. When two fixers apply to one file, each works on what the one before
left. The report after
`--fix` is exactly the report you would get without it, minus what was fixed.

```text
  fixed: 12 file(s) rewritten

summary: files_scanned=103 files_excluded=0 offences=4 baselined=0 fixed=12 ...
```

It works from `syn` spans and never reads the text, so a string literal
containing something that looks like Rust is moved like any other line. It only
touches files a rule it repairs governs, and only where the run applies that
rule — a package that skips it, or a `--rule` selection without it, is left
alone — it never reorders imports — that is rustfmt's — and it changes your
working tree, so read the diff.

## Adopting it on a codebase that has never run it

`--rule` lets you enforce one rule today and the next when it is green. What it
cannot express is *every* rule against **new** code while tolerating what is
already there — which for a codebase with hundreds of existing offences is the
difference between a gate that fails forever and no gate at all.

```bash
cargo stern4rust --write-baseline    # record what is there today
cargo stern4rust                     # from now on, only new offences fail
```

The baseline is keyed on the file, the rule and the description — **not the
line** — so an offence that moves because somebody added an import above it is
still the same offence. Counts are recorded rather than a set, so fixing one of
two identical offences and adding another still passes, while adding a third
does not.

**Nothing is hidden quietly.** Every run that used a baseline names it and says
how much it suppressed, and an entry that no longer matches anything is called
out so the file can be refreshed rather than trusted:

```text
  baseline: stern4rust-baseline.json (417 suppressed)
  1 baseline entries matched nothing -- rerun with --write-baseline to refresh it

summary: files_scanned=312 files_excluded=0 offences=2 baselined=417 rules_broken=1 ...
```

## `stern4rust.toml`

Every switch above can live beside the manifest instead of on the command line,
which is what lets a gate script, a pre-commit hook and a developer's terminal
run the same check:

```toml
baseline = "stern4rust-baseline.json"
data-traits = ["Numeric", "Widget"]
max-files-per-directory = 20
max-subfolders-per-directory = 5
header-file = "docs/header.txt"
offence-threshold = 100
rules = ["header", "tests-layout"]
skip = ["test-file-structure"]
exclude = ["vendor/**"]
```

Every key is optional. **The command line wins, per setting** — override one for
one run without restating the rest. For the list settings that is replacement
rather than merging, because `--rule header` meaning "header *plus* whatever the
file selected" would be the opposite of what naming one rule means everywhere
else here.

### A workspace, in one file

A workspace whose members want different rules says so in a section each, and is
judged in one call:

```toml
header-file = "docs/header.txt"

[package.validation]
skip = ["paired-test-file"]

[package.system-tests]
skip    = ["paired-test-file"]
exclude = ["**/generated/**"]
```

A package with nothing to say needs no section. **Precedence runs command line,
package, root, default**, and each level replaces the one below rather than
adding to it — a package that says `skip = [...]` states its whole skip list.

`baseline` and `offence-threshold` are not keys a section has: a baseline is a
set of fingerprints for one run and the threshold is about how the report ends,
so neither is a property of a package. Nor is `data-traits`: it names traits
another crate declares whose parameters carry data rather than a part --
egui's `Numeric`, a widget handed over to be drawn -- for
`constructor-injection`, which cannot read another crate's traits; a trait of
the workspace's own is read from its code. A section naming a package the run does
not scan is an error, for the reason a misspelled `--rule` is — it reads as a
rule set being applied.

**The report says which rules ran against which package**, and states one roster
where they all agree, so a single-package run reads exactly as it always has:

```text
  node:
  applied: readable-source, arrange-act-assert, ...
  validation:
  applied: readable-source, arrange-act-assert, ...
  not applied: paired-test-file (skipped)
summary: files_scanned=250 ... rules_applied=20 rules_skipped=1
```

The `summary:` line answers for the run as a whole and understates on purpose:
`rules_skipped=1` where one package of four stood a rule down is true and
coarse, and the blocks above it carry the detail. See
[ADR-PerPackageConfiguration](docs/ADRs/ADR-PerPackageConfiguration.md).

An unknown key is an error, not a silently ignored line: a misspelled `exclude`
that quietly did nothing would look exactly like one that worked. A file that
exists and cannot be parsed is an error too — it was written on purpose, and
running as though it were absent would apply a configuration nobody chose.

**The report names the file it used**, so the switches in force are never
invisible:

```text
  config: /path/to/stern4rust.toml
```

## The rules

Each rule is independent, names itself in the report, and can be pointed at a
whole workspace or one package. Every one has an ADR recording why it exists,
what was rejected, and — the part that matters for a checking tool — what it
does **not** catch.

### `readable-source`

Every `.rs` file can be read and parsed. This one exists because silence is
indistinguishable from success: a corrupted file produces no rows, and a file
with no rows looks exactly like a clean file. See
[R004](docs/ADRs/R004-ADR-ReadableSourceRule.md) for the incident that forced it.

### `header`

Every `.rs` file opens with the repository's header, supplied by
`--header-file` because it is never the same twice — MIT here, Apache 2.0 in a
sibling repository, a different year again next year. The offence carries the
whole correct header, not only the line that diverged, so a fix is one pass
rather than a loop. [R001](docs/ADRs/R001-ADR-HeaderRule.md)

### `imported-paths`

Anything this file names -- a function it calls, a type it mentions, a trait it
implements -- is reached through a name it imported, not through a path. A
file's `use` statements are its list of dependencies, and
`syn::parse_file(...)` is a dependency that never reaches that list — the file
compiles with nothing in it mentioning `syn`.

One imported segment is the point rather than an exception: `use std::fs;`
followed by `fs::read_to_string(...)` names the route once at the top and still
says at the call site where the function came from. Type qualifiers —
`Widget::new()`, `Self::inner()` — are left alone. The correction names the
import to add:

```text
src/finding/registry_parser.rs  24  imported-paths  `syn::parse_file` is reached through a path; no import of this file names it
                                             fix: add `use syn::parse_file;` and call `parse_file`
src/settings/args.rs     58  imported-paths  `std::env::args` is reached through a path; no import of this file names it
                                             fix: add `use std::env;` and call `env::args`
```

[R008](docs/ADRs/R008-ADR-ImportedPathsRule.md)

### `directory-file-count`

A directory holds at most **20** `.rs` files, not counting its own index —
`max-files-per-directory` in `stern4rust.toml` changes it. This is the only rule
whose number is taste rather than fact, which is why it is configuration.

It is also the rule most in tension with the others: one struct per file, one
implemented type per file and one test file per source file all manufacture files
by design, so the limit has to be generous enough that the conventions producing
the files are not themselves the offence.

**It cannot be autofixed** — the correction is a `git mv`, a new `mod.rs`, a
declaration in the parent, and a matching move under `tests/`.
[R010](docs/ADRs/R010-ADR-DirectoryFileCountRule.md)

### `directory-subfolder-count`

At most **5** subfolders per directory, checked at every level. The counterweight
to the rule above: that one creates folders, and without this the cheapest way to
satisfy it is a folder per file. It finds nothing across the family today and
says so.
[R011](docs/ADRs/R011-ADR-DirectorySubfolderCountRule.md)

### `registry-completeness`

A registry declares every module beside it, so nothing in the tree goes
uncompiled. A `mod.rs` that is valid and simply fails to mention `alpha_tests`
leaves `alpha_tests.rs` uncompiled — it still exists, still looks like a test
file, and nothing runs it.

Only the silent direction is checked. `pub mod missing;` with no `missing.rs` is
a compile error `rustc` already reports; an orphan `.rs` file produces no error
and no warning at all.

On its first run it found **8 never-compiled test files** in a published sibling
tool — about thirty tests that had never once executed.
[R009](docs/ADRs/R009-ADR-RegistryCompletenessRule.md)

### `module-registry`

A `mod.rs` or `lib.rs` is a registry and holds nothing else: the header, the
crate-level attributes, `extern crate alloc`, and `pub mod` declarations. A type
defined in a registry has no file named after it.
[R006](docs/ADRs/R006-ADR-ModuleRegistryRule.md)

### `single-implemented-type`

A source file outside `tests/` holds at most one type that carries behaviour —
one `struct` or `enum` that is both declared in the file and has an `impl`
block. Structs and enums *without* `impl` blocks are unlimited, so the payload
types a subject needs stay beside it. The offence names the type to move and the
file to move it to.
[R007](docs/ADRs/R007-ADR-SingleImplementedTypeRule.md)

### `named-subject`

A source file is named after its subject: a type it implements -- declared there
with an `impl` block -- or, with none, one of the traits and types it declares.
The stem may be the type's name or its last words, since the words in front
usually belong to the crate: `loopback/src/driver.rs` holding `LoopbackDriver`
is named after it, `listener.rs` holding `UdpListenerTask` is not. `lib.rs`,
`main.rs`, `mod.rs`, `build.rs`, `tests/`, `benches/`, `examples/` and
`src/bin/` are exempt, and a file of functions alone has nothing to be named
after. The offence names the file to rename to.
[R023](docs/ADRs/R023-ADR-NamedSubjectRule.md)

### `owned-functions`

A file with a subject owns its functions. A source file that declares a type or
a trait, or holds an impl block, holds no free function -- at module level, in an
inline module, or nested in another function. The offence says where it goes:
into the subject's impl as an associated function when the impl calls it or it
names the subject, otherwise into a file of its own. Functions a framework or
the language requires free (`#[embassy_executor::task]`, `#[panic_handler]`,
`#[no_mangle]`, `extern "C"` and the like) and `main` in an entry file are left
alone, and so is a file of functions alone. `tests/`, `lib.rs`, `mod.rs` and
`build.rs` are exempt.
[R024](docs/ADRs/R024-ADR-OwnedFunctionsRule.md)

### `pure-traits`

A trait declares; it does not implement. No method in a `trait` declaration in
`src/` may have a default body.

A default reads as a convenience and works as a decision nobody made: an
implementor that says nothing about a method is indistinguishable from one that
considered it and found the default right. Removing the body makes every
implementor answer in its own file.

The other half — that every implementor implements every method — needs no rule
here. With no default to fall back on, `rustc` rejects an incomplete impl with
`E0046`, so only the half the compiler is silent about is checked.

Associated types and associated constants may still carry defaults; neither is
behaviour. `tests/` is exempt, where a trait with a body is a deliberate fake.
[R014](docs/ADRs/R014-ADR-PureTraitsRule.md)

### `returned-mutations`

A function returns its output; it does not write it through a `&mut` parameter.
Any parameter in `src/` whose type is, or structurally contains, a mutable
reference is reported against that parameter, with the correction to return the
new value instead.

`&mut self` is left alone -- it is the one mutating channel the standard keeps.
So is a trait impl, whose signature is the trait's: where the trait is your own,
the `&mut` is reported once, at the declaration. A callback's own contract,
`impl FnMut(&mut T)` or `fn(&mut T)`, is not descended into. `tests/` is exempt.
[R022](docs/ADRs/R022-ADR-ReturnedMutationsRule.md)

### `immutable-returns`

A function does not hand out a mutable reference. Any function in `src/` whose
return type is, or structurally contains, a mutable reference is reported --
`-> &mut T`, `-> Option<&mut T>`, `-> (usize, &mut [T])` -- with the correction
to return the value or give the type a method that makes the change, and for
`-> &mut Self` to take and return `self` by value.

`returned-mutations`' mirror: that rule stops a mutation coming in through a
parameter, this one stops it going out through a return value. `&'static mut` is
left alone -- a static handed over once, as an embedded executor needs, with no
type behind it -- and so are trait impls, reported at the author's own trait
declaration, and a returned callback's contract. `tests/` is exempt.
[R028](docs/ADRs/R028-ADR-ImmutableReturnsRule.md)

### `distinct-tuple-elements`

A tuple in a return type repeats no element type. `-> (u64, u64)` says nothing
about which number is which, and a caller that swaps them still compiles; a
struct with named fields says it instead. Reported wherever the tuple sits --
`Option<(Instant, Instant)>`, `Vec<(usize, usize)>` -- in private functions as
much as public ones, once per function, naming the tuple and the type it
repeats.

Types are compared as written, lifetimes ignored and nothing resolved:
`&'a str` and `&'static str` are one type, and `(Height, u64)` passes -- an alias
that names a meaning is the cure. Tuples of distinct types, a returned
callback's parameter list and trait impls are left alone. `tests/` is exempt.
[R029](docs/ADRs/R029-ADR-DistinctTupleElementsRule.md)

### `leading-constants`

A source file reads header, imports, constants, then everything else. A
module-level `const` or `static` declared after any other item -- a struct, an
enum, a trait, an impl, a function, a type alias, an inline module, a macro --
is reported once per file, at the first one, naming the item it follows.

Module-level items are order-independent in Rust, so where a constant sits is
pure layout: a file's numbers belong at its top, where a reader looks for them,
not beside their first reader. Imports and `mod` declarations are not judged
here, an inline module's contents are not looked at, and registries and
`tests/` are exempt.

`--fix` moves every misplaced constant, with its attributes and the comment
directly above it, to the end of the constants group -- straight after the
imports when there is none -- and touches nothing else. It declines a file with
a `macro_rules!`, a constant sharing a line with another item, and a file whose
opening comment runs into its first item; their offences stay, and say why.
[R031](docs/ADRs/R031-ADR-LeadingConstantsRule.md)

### `shared-constants`

A module-level constant is private, or public and shared from a constants file.
A `pub const` in `src/` is reported when no other file reads it, when exactly
one does -- which could hold it privately --, and when two or more do but it
sits beside a type or a function rather than in a file of imports, constants,
statics and type aliases. `pub(crate)` and its kin are reported on their own:
private, or public and shared.

Readers are counted by name across the whole workspace, `tests/` and sibling
crates included, so a constant only another member reads is shared all the
same; a run scoped to one member still counts the others. Statics are state and
stay with their owner, associated constants are their type's, and registries
and `tests/` are exempt. A library whose constants other repositories read
skips the rule by name. [R032](docs/ADRs/R032-ADR-SharedConstantsRule.md)

### `implemented-in-one-file`

A type's inherent impl lives in one file. A type with inherent `impl` blocks in
two or more files of its package is reported once, at its declaration, naming
every file -- the converse of `single-implemented-type`, which keeps a file to
one type. Rust accepts an inherent impl in any file of the crate, so a type that
grew can be continued file after file, and whatever those files share has to be
`pub(crate)`.

A type is the last segment of the path an impl is for, so `impl<T> Store<T>` and
`impl crate::store::Store` are one type. A name declared in two or more files is
read as alternatives, each implemented beside its own declaration. Where the
impls sit in files a `#[cfg]` selects -- on the file's `mod` declaration, on the
file, or on the impl -- the correction offers a trait with a type per platform;
otherwise the declaring file, or a split into types of their own. Trait impls are
left alone, and `tests/` is exempt.
[R026](docs/ADRs/R026-ADR-ImplementedInOneFileRule.md)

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
exempt. [R025](docs/ADRs/R025-ADR-PublicOrPrivateRule.md)

### `ordered-impl-functions`

An inherent impl block lists its functions in a fixed order: constructors,
fewest parameters first, then its `pub` functions, then the rest, each
alphabetical, with its constants and types ahead of them all. A constructor is a
function with no receiver whose return type names `Self` or the impl's type,
directly or wrapped -- `Result<Self, E>`, `Option<Self>`, `(Self, Vec<Outcome>)`
-- whatever its visibility. One offence per block, at the impl, naming the first
member out of place and the one it belongs before.

In a repository written mostly by agents the author changes every session, so
narrative order drifts and every placement is a judgement; a fixed order is the
same in every session and keeps a new function's diff to the lines it adds.
Order within an impl means nothing to the compiler, so `--fix` repairs it: whole
members, with their attributes, doc comments and the comment directly above
them, one blank line apart. It declines a block with a macro invocation among
its items, two members on one line, or a comment standing free between two
functions. Trait impls keep the trait's order and are left alone; `tests/` is
exempt. [R027](docs/ADRs/R027-ADR-OrderedImplFunctionsRule.md)

### `typed-errors`

A library's public functions fail with an error type of their own. A public
function of the library target -- a `pub fn`, a `pub` method, a method of a `pub`
trait, reported at the trait -- whose return type holds a `Result` failing with
a `String`, a `&str` or a boxed `dyn ...Error` is reported at its name.

`Result<T, String>` makes a failure a sentence: a caller can print it and do
nothing else, and a test pinning a failure path pins its wording. An error type
of the crate's own lets a test match the failure it means. The library target is
`src/lib.rs` and every file its module declarations reach; a binary's files --
`src/main.rs`, `src/bin/`, what only they declare -- end on a terminal and are
left alone, and a package that is a library only in form, a harness or an
`xtask`, can skip the rule in `stern4rust.toml`. Trait impls are left alone;
`tests/` is exempt. [R030](docs/ADRs/R030-ADR-TypedErrorsRule.md)

### `declared-by-name`

A module is declared by name — `mod alpha;` reaches `alpha.rs` or
`alpha/mod.rs`. `#[path = "..."]` on a `mod` is an offence, anywhere in the
package.

Not a rule about taste: `#[path]` is what makes `registry-completeness` give a
confident wrong answer, reporting a perfectly compiled file as never compiled.
That rule resolves declarations by convention, and this is what holds the
convention up.

`#[cfg_attr(unix, path = "...")]` is left alone — a platform-gated module is the
one honest use, and reporting it would accuse correct code.
[R018](docs/ADRs/R018-ADR-DeclaredByNameRule.md)

### `ordered-imports`

Imports in `src/` run in alphabetic order, on the pairs where the alphabet is
the authority. `test-file-structure` has asked this of `tests/` since 0.2.0;
nothing asked it of the source tree, which is where `imported-paths` adds lines.

The stand-downs are the design: `cargo fmt` runs first and sorts `self`,
`super`, `crate` and uppercase-initial paths itself, so demanding the alphabet
there would write a file no edit could make green.

Pairs it does judge are compared on the parsed path, not the line: a trailing
`;` would otherwise sort `aaa::select` after `aaa::select4`, and a leading
`pub ` would sort every re-export above every import.
[R019](docs/ADRs/R019-ADR-OrderedImportsRule.md)

### `workspace-dependencies`

A workspace declares its dependencies once, in the root, and every member takes
them with `.workspace` notation.

The three things this asks for — the root holds every reference, members use
`.workspace`, members declare nothing new — are one check, because `cargo`
refuses to build a `workspace = true` the root does not declare. Read from the
TOML, since resolution erases how a dependency was written. A package that is
not a workspace is silently skipped.
[R021](docs/ADRs/R021-ADR-WorkspaceDependenciesRule.md)

### `distinct-dev-dependencies`

A `[dev-dependencies]` entry gives the tests something `[dependencies]` does
not. One that repeats a dependency, written the same way, and adds no feature,
no default features and no optional crate to it is reported, with the
correction to delete it -- cargo accepts the line and cargo-shear does not look
for it. A repeat that adds a feature, such as `tokio` with `test-util`, is the
only way cargo gives the tests one and is left alone; so is a pair written
unlike, one inherited from the workspace and one spelled out. Target tables are
read, and every package is judged, workspace or not.
[R039](docs/ADRs/R039-ADR-DistinctDevDependenciesRule.md)

### `spdx-matches-manifest`

Every file's `SPDX-License-Identifier` says what the manifest's `license` says.

The expected value comes from the package being judged rather than from a flag,
so unlike `header` this needs no `--header-file` — it can hold in a repository
that has no header file at all. A manifest naming no licence leaves the rule not
applied rather than offended.
[R020](docs/ADRs/R020-ADR-SpdxMatchesManifestRule.md)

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
[R017](docs/ADRs/R017-ADR-ArrangeActAssertRule.md)

### `paired-test-file`

A `tests/<path>/<X>_tests.rs` names the source file it exercises, and that file
exists — `tests/a/b_tests.rs` pairs with `src/a/b.rs`, matched by path rather
than by name alone.

The other side of the pairing from `twin4rust`, which starts at a source file
and looks for its test. Nothing asked the reverse, and a test file outlives the
module it was named for silently: it still compiles, still runs, still passes.

`all_tests.rs` and `_proptest_tests.rs` are exempt. The rule assumes the package
is mirrored — a harness crate whose `tests/` are scenarios named after
behaviours rather than files should `--skip` it.
[R016](docs/ADRs/R016-ADR-PairedTestFileRule.md)

### `test-file-name-postfix`

A file under `tests/` holding at least one test is named `<X>_tests.rs`.

The name is what pairs a test file with the source file it exercises. That
pairing was enforced from one side only — `twin4rust` starts at a source file
and looks for its test — so a file full of tests under any other name sat
outside it, invisible to every rule here.

One direction only: holding a test obliges the name. `src/` is exempt, because a
`#[test]` there is `test-free-source`'s offence and the file needs to *move*
rather than be renamed; registries are exempt because `mod.rs` cannot be renamed
at all. The correction names the exact path to rename to.
[R015](docs/ADRs/R015-ADR-TestFileNamePostfixRule.md)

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
[R002](docs/ADRs/R002-ADR-TestFileStructureRule.md) records what that costs.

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
[R002](docs/ADRs/R002-ADR-TestFileStructureRule.md)

### `test-free-source`

Tests live in `tests/`, and the production source tree carries none of them. A
`#[cfg(test)] mod tests` inside `src/` is invisible to everything else here: it
is not the mirrored test file `twin4rust` looks for, it is not declared from
`all_tests.rs`, it has no required shape, and it is compiled under a
configuration the shipped build never uses.

`#[cfg_attr(test, ...)]` is caught for the same reason: a type carrying a derive
only under test means one thing to the tests and another to the shipped build.

The line is `test`, not conditional compilation. `#[cfg(feature = "...")]` and
`#[cfg_attr(feature = "serde", derive(Serialize))]` are ordinary library work
and are left alone — a feature is selectable by the shipped build, so what is
tested is what somebody runs. `test` is the one predicate no shipped build ever
sets. [R005](docs/ADRs/R005-ADR-TestFreeSourceRule.md)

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
[R012](docs/ADRs/R012-ADR-TestNamingRule.md)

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
[R013](docs/ADRs/R013-ADR-TestedPublicApiRule.md)

### `behaviour-tests`

A test that names a record of its package exercises some behaviour of the package. One that calls nothing but the
record's accessors and derived traits tests the compiler -- that a derived `Default` gives zeros, that a clone equals
its original -- and its check belongs in the test of the code that uses the record. A type writing a trait method by
hand, a `fmt` or a `from_str`, is not a record here, and a macro the rule cannot see into counts as behaviour, so a
test is never accused on a guess. twin4rust asks the same question per file.
[R040](docs/ADRs/R040-ADR-BehaviourTestsRule.md)

### `tests-layout`

A tests folder is reached through exactly one door: `tests/all_tests.rs`, plus a
`mod.rs` in every subfolder on the way down. Miss one and the files beneath it
are never compiled — they still exist, still look like tests, and nothing runs
them. The failure is silent by construction, because a test that is never
compiled cannot fail. [R003](docs/ADRs/R003-ADR-TestsLayoutRule.md)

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
[R033](docs/ADRs/R033-ADR-TimelessTestsRule.md)

### `injected-time`

Time reaches production code through a port. In a library's `src/`, a function
reading a clock, waiting on a timer or racing one -- the calls `timeless-tests`
lists -- is reported once, at its name, unless it implements a trait the package
declares: the adapter a test replaces with a clock it drives. `impl Display`
reading the clock is behind no seam, and is reported. A binary's files are the
composition root, where the real clock is chosen, and are left alone.

It is what makes `timeless-tests` satisfiable for code with a timeout, and what
keeps a protocol core time-free. A workspace whose libraries are runtime --
firmware, transport, hardware -- skips it at its root and lets the core it holds
take it back:

```toml
skip = ["injected-time"]

[package.node]
skip = []
```

[R034](docs/ADRs/R034-ADR-InjectedTimeRule.md)

### `records-and-objects`

Every struct in `src/` is a record or an object, by its impl blocks anywhere in
the package. A record has no behaviour -- no inherent method but getters, plain
constructors and `with_` steps, no impl of a trait outside a fixed list of value
traits -- so its fields are all `pub` and it has no accessors: it is built by
literal. An object has behaviour, and its fields are all private. One offence
per struct, at its name: a getter-only record, a record with a field that is not
`pub`, an object with a field that is not private, a newtype's by position.
`tests/` and `#[cfg(test)]` code are exempt, and enum variants' fields are the
language's.
[R035](docs/ADRs/R035-ADR-RecordsAndObjectsRule.md)

### `record-home`

A record or a data enum lives where its consumers put it: `pub` in a file named
after it when the crate's public API names it, when nothing uses it, or when two
or more files -- or any test or other crate -- do; private, inside the one file
that uses it, otherwise. The declaring file's own code counts as a user,
consumers are counted across the workspace, and one offence per type, at its
name, says where it goes. An enum with behaviour is an object, and not this
rule's. [R037](docs/ADRs/R037-ADR-RecordHomeRule.md)

### `injected-dependencies`

A type does not build its own dependencies: in `src/`, a field declared as a
trait -- a `dyn Trait` or a trait-bounded type parameter, as it is or in a
`Box`, `Rc`, `Arc`, `Option`, `Vec` or reference -- receives only what the
caller passed in: a parameter, as it is or wrapped, shared, cloned or
converted, or `None`. Judged in every constructor, every `Default`, `From` and
`TryFrom` impl, everything a constructor hands another constructor of its type,
and every `self.field = ...` elsewhere. A builder, a type whose `build(self)`
returns another type, composes and is not judged.
[R038](docs/ADRs/R038-ADR-InjectedDependenciesRule.md)

### `constructor-injection`

A dependency enters a type through its constructor: in `src/`, no method or
function takes one on each call. A dependency is a parameter whose type is a
seam bounded by a trait that says what a part does -- not a closure, a future,
a conversion, an iteration, a byte stream or a value -- and a record holding
one counts as it. Judged in every inherent method and associated function,
every free function and every method a trait declares; a constructor, a
builder, a factory -- whatever returns a dependency or a type that holds one,
or hands the part into a returned type that could hold it --, a trait's
implementation, `main` and a task compose and are not judged.
[R041](docs/ADRs/R041-ADR-ConstructorInjectionRule.md)

## Output

Clean:

```text
stern4rust report

All rules are satisfied.
```

Broken — grouped by file, then by line, each offence followed by what to do
about it:

```text
stern4rust report

file                     line  rule          offence
-----------------------  ----  ------------  ------------------------------------------------------
tests/all_tests.rs          1  tests-layout  the import `use std::fmt;` does not belong in a registry
                                             fix: move the import `use std::fmt;` out of the registry into the file that needs it
tests/all_tests.rs          3  tests-layout  the constant `LIMIT` does not belong in a registry
                                             fix: move the constant `LIMIT` out of the registry into the file that needs it
tests/rules/deep/mod.rs     1  tests-layout  a tests subfolder has no mod.rs, so nothing in it is compiled
                                             fix: create tests/rules/deep/mod.rs with the header and one `pub mod` line per file in that folder

summary: files_scanned=4 offences=3 rules_broken=1
```

Two things every offence carries. It **names the thing it is about** — "something
in this file is not a declaration" is true of the whole file and actionable
nowhere in it. And it carries a **correction**: what to do, not only what is
wrong. That field is required rather than optional, so a rule that can say what
is broken has to say how to fix it.

### `--offence-threshold`

A first run against a large codebase can find a thousand offences, and a
thousand rows is not a report — it is a wall that gets scrolled past. The
report prints the first 100 by default:

```text
... and 47 more offences not shown. Raise --offence-threshold (currently 100, use 0 for all) to see them.

summary: files_scanned=312 offences=147 rules_broken=4
```

**The cap is on what is shown and never on what is counted.** `offences=147`
is the true total, the omitted count is stated outright, and the exit code is
decided from every offence rather than from the printed ones — capping to 1
still exits `2` if there are 200. A report that quietly said 100 when the tree
held 147 would be the precise failure this tool exists to catch, and it would
be this tool committing it.

Because offences are sorted by file then line, what survives the cap is whole
files from the top rather than a scattering across the tree: fix what is shown,
re-run, get the next file.

### Adopting it on an existing codebase

A first run against a codebase that has never been checked will find hundreds of
offences, and a gate nobody can turn on is a gate nobody turns on. `--rule`
narrows the run to what you are ready to enforce:

```bash
cargo stern4rust --header-file docs/header.txt --rule header
```

Measured against `braintax4rust`, which has never been through this tool:

| run | offences |
|---|---:|
| every rule | 259 |
| `--rule imported-paths` | **50** |

259 is a wall; 50 is an afternoon. Enforce one rule today, add the next when the
first is green.

`--skip` is the other direction — everything except the one that is noisy for
you. Skipping wins over selecting, so a rule named in both is not applied.

**A run that did not apply every rule never claims otherwise.** Every report
names the rules it applied, and names the ones it did not along with why:

```text
All applied rules are satisfied.

  applied: readable-source, test-file-structure, test-free-source, tests-layout
  not applied: header (needs --header-file)

summary: files_scanned=61 offences=0 rules_broken=0 rules_applied=4 rules_skipped=0 rules_unconfigured=1
```

Three states, not two. A rule you turned off with `--skip` is *skipped*; a rule
that could not run because you did not pass `--header-file` is *unconfigured*.
Calling the second one skipped would blame you for a choice you did not make;
calling it nothing at all would let the run check less than it appears to. The
JSON carries `rules_applied`, `rules_skipped` and `rules_unconfigured`.

An unknown rule name is an error, not a switch that quietly matches nothing —
as is `--rule header` without `--header-file`, which would otherwise apply no
rules at all. Both exit `1`.

## `--format json`

The table is sized to its contents and meant for a person; nothing can parse it
reliably, since paths and descriptions both contain spaces. `--format json`
renders the same run as a document:

```json
{
  "files_scanned": 4,
  "offences_found": 3,
  "rules_broken": 1,
  "offences": [
    {
      "file": "tests/all_tests.rs",
      "line": 3,
      "rule": "tests-layout",
      "description": "the constant `LIMIT` does not belong in a registry, ...",
      "correction": "move the constant `LIMIT` out of the registry into the file that needs it",
      "subject": "the constant `LIMIT`",
      "expected": null
    }
  ]
}
```

`correction` is what to do about the offence, and is always present.
`subject` is the thing the offence is about. `expected` is the correct text
where the rule knows it — the header rule puts the entire header there, so a
consumer applies the fix in one pass instead of re-running to find the next
wrong line. Every key is always present, so the shape does not vary.

## Exit codes

The family shares one contract, so a wrapper script can tell the two apart:

| code | meaning |
|---|---|
| `0` | every rule satisfied |
| `1` | the tool could not run — bad manifest, unknown package |
| `2` | at least one rule was broken |

Only `2` is a finding. A script that treats every non-zero code the same cannot
distinguish "your code has a problem" from "I could not look at your code",
which is the difference between a real failure and a broken CI step.

The line between `1` and `2` is whether the work can still be enumerated. A bad
manifest leaves no list of files to judge and is a `1`. A single unreadable file
is a `2`, reported against `readable-source` like any other finding — it is a
fact about the tree, and aborting on it would discard every offence already
found in every other file.

## Documentation

| document | what it is for |
|---|---|
| [RULES.md](docs/RULES.md) | what each rule requires, every offence it can emit, and what it does **not** catch |
| [ARCHITECTURE.md](docs/ARCHITECTURE.md) | the pipeline, the components, and how to add a rule |
| [ADRs/](docs/ADRs/README.md) | the load-bearing decisions. `R<NNN>-ADR-` for a rule, unnumbered `ADR-` for the machinery |
| [IMPLEMENTED-FEATURES.md](docs/IMPLEMENTED-FEATURES.md) | what is built today |
| [OPEN_POINTS.md](docs/OPEN_POINTS.md) | known gaps in what is built, sharpest first |
| [ROADMAP.md](docs/ROADMAP.md) | where this is going, and what it will not do |

There is no `FORMULA.md`, unlike `crap4rust`, `iceberg4rust` and `grip4rust`.
Nothing here is scored: a rule is satisfied or it is not.

Every rule has an ADR, because a rule is the unit a reader argues with when it
fails their build. Each records what the rule requires, what was rejected on the
way there, and — the part that matters most for a checking tool — what it does
**not** catch.

## Licence

MIT — see [LICENSE](LICENSE).
