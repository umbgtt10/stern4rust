# stern4rust rules

Twenty-one rules of stern4rust -- the shape and the style of a workspace: its
layout, its manifests, its headers and how its source reads. Each is independent
and names itself in the report. This is the reference; the reasoning behind each
one is in its ADR, numbered as it was when the three tools were one.
[RULES.md](RULES.md) says which rule is whose, what every rule carries -- a
correction and an explanation -- and what every tool shares: what is not walked,
and the output.

`cargo stern4rust --rules` prints these, in text or with `--format json`, without
scanning anything.

| rule | ADR | needs configuration |
|---|---|---|
| `readable-source` | [R004](ADRs/R004-ADR-ReadableSourceRule.md) | no |
| `declared-by-name` | [R018](ADRs/R018-ADR-DeclaredByNameRule.md) | no |
| `directory-file-count` | [R010](ADRs/R010-ADR-DirectoryFileCountRule.md) | optional, default 20 |
| `directory-subfolder-count` | [R011](ADRs/R011-ADR-DirectorySubfolderCountRule.md) | optional, default 5 |
| `imported-paths` | [R008](ADRs/R008-ADR-ImportedPathsRule.md) | no |
| `registry-completeness` | [R009](ADRs/R009-ADR-RegistryCompletenessRule.md) | no |
| `paired-test-file` | [R016](ADRs/R016-ADR-PairedTestFileRule.md) | no |
| `test-file-name-postfix` | [R015](ADRs/R015-ADR-TestFileNamePostfixRule.md) | no |
| `test-free-source` | [R005](ADRs/R005-ADR-TestFreeSourceRule.md) | no |
| `tests-layout` | [R003](ADRs/R003-ADR-TestsLayoutRule.md) | no |
| `module-registry` | [R006](ADRs/R006-ADR-ModuleRegistryRule.md) | no |
| `ordered-imports` | [R019](ADRs/R019-ADR-OrderedImportsRule.md) | no |
| `spdx-matches-manifest` | [R020](ADRs/R020-ADR-SpdxMatchesManifestRule.md) | `license` in the manifest |
| `workspace-dependencies` | [R021](ADRs/R021-ADR-WorkspaceDependenciesRule.md) | no |
| `distinct-dev-dependencies` | [R039](ADRs/R039-ADR-DistinctDevDependenciesRule.md) | no |
| `named-subject` | [R023](ADRs/R023-ADR-NamedSubjectRule.md) | no |
| `distinct-tuple-elements` | [R029](ADRs/R029-ADR-DistinctTupleElementsRule.md) | no |
| `leading-constants` | [R031](ADRs/R031-ADR-LeadingConstantsRule.md) | no |
| `shared-constants` | [R032](ADRs/R032-ADR-SharedConstantsRule.md) | no |
| `ordered-impl-functions` | [R027](ADRs/R027-ADR-OrderedImplFunctionsRule.md) | no |
| `header` | [R001](ADRs/R001-ADR-HeaderRule.md) | `--header-file` |

## `readable-source`

Every `.rs` file can be read and parsed.

This one exists because silence is indistinguishable from success. The other
parsing rules give up quietly on source they cannot read, trusting `rustc` to
say so more clearly — right for a file somebody is editing, wrong for a file
nobody is looking at. A corrupted file produces no rows, and a file with no rows
looks exactly like a clean file.

| offence | correction |
|---|---|
| file could not be read | check that the file exists and that its permissions allow reading it |
| file does not parse as Rust | correct the syntax error rustc reports, or restore the file if it is corrupted |

**Does not catch:** anything about validity beyond parsing. A file that parses
but does not compile — unknown type, borrow error, missing import — is this
rule's idea of fine, and rightly so.

## `header`

Every `.rs` file opens with the repository's header, supplied by
`--header-file`.

The expected text is data because it is never the same twice: MIT here,
Apache 2.0 in a sibling repository, a different year again next year. The
comparison is exact after normalisation — a BOM, CRLF line endings and a
trailing newline in the header file are all absorbed, so a wrong year or a
swapped licence line still fails while a Windows checkout does not.

Exactly one offence per file: the first divergence. A file with no header at all
would otherwise emit one row per header line and bury the workspace behind it.
The offence carries the **whole** expected header in `expected`, so the fix is
one pass rather than a loop.

| offence | correction |
|---|---|
| file is empty, so it carries no header | make the first N lines of the file match the expected header |
| expected `X` but found `Y` | *(same)* |
| file has N lines but the header is M | *(same)* |

**Does not catch:** it compares text and nothing else. A well-formed header
naming the wrong copyright holder passes. An SPDX identifier disagreeing with
`Cargo.toml` used to pass too; `spdx-matches-manifest` now holds those two
together, and does so without needing `--header-file`.

## `directory-file-count`

A directory holds at most **20** `.rs` files, not counting its own index.
`max-files-per-directory` in `stern4rust.toml` changes the limit.

This is the only rule whose number is taste rather than fact, which is why it is
configuration. It is also the one most in tension with the rest: one struct per
file, one implemented type per file and one test file per source file all
manufacture files by design, so the limit has to be generous enough that the
conventions producing the files are not themselves the offence.

Registries do not count -- a `mod.rs`, `lib.rs` or `all_tests.rs` is an index
*of* the directory rather than something *in* it. `main.rs` does count: it is an
entry point holding real code.

| offence | correction |
|---|---|
| `src` holds 42 files, more than the 20 a directory may hold | group the files of `src` into subfolders of at most 20 each, each with its own `mod.rs` declared by this index |

Reported against the directory's index, because that is where the `pub mod`
lines for the new subfolders have to go.

**Does not catch:** size. Twenty files of two thousand lines each satisfy it --
that is `crap4rust`'s question. Non-`.rs` files are invisible. And it does not
say *where* to split: a cap forces a division and is silent about which one.

**It cannot be autofixed.** The correction is a `git mv`, a new `mod.rs`, a
declaration in the parent, and a matching move under `tests/`.

## `directory-subfolder-count`

A directory holds at most **5** subfolders containing source, checked at every
level so that pushing sprawl one directory down does not escape it.
`max-subfolders-per-directory` changes the limit.

The counterweight to `directory-file-count`: that rule creates folders, and
without this one the cheapest way to satisfy it is a folder per file.

| offence | correction |
|---|---|
| `src` holds 7 subfolders, more than the 5 a directory may hold | group the subfolders of `src` so that no directory holds more than 5 |

**It finds nothing today.** Across eight repositories the deepest tree is two
levels and no directory has more than one subfolder. It is a guard against a
shape the family has not reached, kept because `PackageTree` already models what
it needs and because the folders it counts are about to be created.

**Does not catch:** what is in the folders -- five subfolders of two hundred
files each satisfy it, and `directory-file-count` is what catches that. The two
are only meaningful together.

## `imported-paths`

Anything this file names -- a function it calls, a type it mentions, a trait it
implements, a macro it invokes, a variant it matches -- is reached through a
name it imported, not through a path.

A file's `use` statements are its list of dependencies. `syn::parse_file(...)`
compiles with nothing in the file mentioning `syn`, so a reader scanning the top
to find out what this file needs is quietly given a wrong answer.
`std::env::args()` is a different cost: it spells out at the call site a route
that belongs at the top, and spells it out again at every other call.

Type position costs the same and was added in `0.11.0`. `-> std::io::Result<()>`
and `impl std::fmt::Display for Widget` leave the import list just as wrong --
in the second case, nothing at the top says this file implements `Display`.

Three shapes are left alone. An **unqualified** call has nothing to import. A
**type qualifier** -- `Widget::new()`, `Self::inner()` -- is not a path standing
in for an import, since the type itself was imported and the qualifier says which
type is being constructed. And **one imported segment** -- `use std::fs;` with
`fs::read_to_string(...)` -- is the point of the rule rather than an exception to
it: it names the route once and still says at the call site which module the
function came from. A bare `read_to_string(...)` would satisfy a stricter rule
while saying strictly less.

Module and type are told apart by **case**, a convention rather than a
resolution, because this tool has no type information. The primitives are the
exception, and they are named rather than guessed: `u8` through `u128`, the
signed and pointer-sized forms, `f32`, `f64`, `bool`, `char` and `str` are
types whatever their case says. Reading `u64` as a module made
`u64::from_le_bytes` an offence whose correction was `use u64::from_le_bytes;`
-- which does not compile, since a primitive's inherent function cannot be
imported at all. Matched whole, so a module named `u64_helpers` is still a
module.

| offence | correction |
|---|---|
| `syn::parse_file` is reached through a path | add `use syn::parse_file;` and call `parse_file` |
| `std::env::args` is reached through a path | add `use std::env;` and call `env::args` |

The two shapes split differently on purpose. A two-segment path imports whole,
because `use syn;` would be legal and leave the call site unchanged. A longer one
imports all but the last segment, keeping `env` because `env::args()` reads
better than a bare `args()`.

Applies to **both** productive and test files -- the only rule so far with no
`tests/` exemption, because a test file has the same reader and the same list of
dependencies at its top.

The arguments of the **standard macros** -- `assert!`, `assert_eq!`, `vec!`,
`format!`, `matches!` and the rest of the family `behaviour-tests` reads -- are
code the file wrote, and are checked as any other code is:
`assert_eq!(std::string::String::from("a"), "a")` is reported at its own line,
and so is a path in a macro nested in one. Before, `syn` kept a macro's
arguments as unparsed tokens and the rule never saw them, which in a test file,
where most calls sit inside an assertion, left most of the file unchecked.

A **pattern** names its dependency as a call does, and is judged the same way:
`syn::Item::Fn(item) =>` in a `match` arm, `if let std::cmp::Ordering::Less =`,
`let syn::ItemFn { sig, .. } =` and the pattern `matches!` holds are each
reported, with the same correction -- add `use syn::Item;` and call
`Item::Fn`. A variant qualified by its imported enum, `Item::Fn(_)`, passes, as
`Item::new()` does.

The body of a macro **outside the standard family** is checked where it reads
as code: as a list of expressions, as `prop_assert_eq!` and `prop_oneof!` hold;
else through its brace groups that parse as blocks, as a `proptest!` test's
body and an arm of `tokio::select!` are. Two kinds are never read, since their
body is not code the file wrote: `quote!`, `quote_spanned!`, `parse_quote!` and
`format_ident!`, which spell a generated path in full on purpose, and the
compiler's built-ins whose body is tokens or text -- `stringify!`,
`include_str!`, `concat!`, `env!`, `asm!` and their kind.

A **macro's own path** names its dependency as a function's does:
`std::vec![...]`, `serde_json::json!(...)` and `tokio::select! { ... }` are
reported with the import that replaces them -- add `use serde_json::json;` and
call `json!`. A macro by its name alone, or through one segment the file
imported, passes; `quote::quote!`'s path is judged though its body is not.
`use std::vec;` brings the module `vec` with the macro, so a correction is
worth a build before it is kept.

**Does not catch:** what another macro's body holds outside a list of expressions and its
blocks -- a `proptest!` test's strategies, `a in proptest::collection::vec(..)`,
sit in no block. A standard macro whose body is not a list of expressions is
left alone. And a lowercase-named type or an uppercase-named module is judged
by its case rather than by what it is.

## `test-free-source`

Tests live in `tests/`, and the production source tree carries none of them.

A `#[cfg(test)] mod tests` inside `src/` is invisible to everything else: it is
not the mirrored test file `twin4rust` looks for, it is not declared from
`all_tests.rs`, it has no required shape, and it is compiled under a
configuration the shipped build never uses — so it can drift out of step with
the code it tests and no build notices.

Three shapes, all outside `tests/`:

- a function carrying a test attribute, matched on the **last path segment**, so
  `#[tokio::test]` counts without enumerating harnesses
- `#[cfg(...)]` whose predicate mentions `test`
- `#[cfg_attr(...)]` whose predicate mentions `test`

Both `cfg` forms are recognised through the *predicate*, so `any(test, ...)` and
`not(test)` are caught. The predicate is scanned for an **identifier**, not a
substring, so `#[cfg(feature = "test")]` is a feature named test and not a gate.

The walk descends into inline modules. An item that is itself an offence is not
descended into — a `#[cfg(test)]` module is one decision, not one per test
inside it.

**The line is `test`, not conditional compilation.**
`#[cfg(feature = "...")]` and `#[cfg_attr(feature = "serde", derive(Serialize))]`
are ordinary library work and are left alone: a feature is selectable by the
shipped build, so what is tested is what somebody runs. `test` is the one
predicate no shipped build ever sets.

| offence | correction |
|---|---|
| the `#[cfg(test)]` module `X` | move the tests to `tests/<mirror>_tests.rs` and delete this from the source tree |
| the test function `X` | *(same)* |
| the `#[cfg_attr(test, ...)]` on the struct `X` | apply the attribute unconditionally, or move what it guards into `tests/<mirror>_tests.rs` |

The correction names the **mirrored file** — `src/<path>.rs` maps to
`tests/<path>_tests.rs`, the same pairing `twin4rust` enforces.

**Does not catch:** a test-only helper carrying no test attribute and no gate —
an ordinary `pub fn make_test_widget()` — is invisible, because nothing in the
source distinguishes it from production code.

## `registry-completeness`

A registry declares every module beside it: each sibling `.rs` file, and each
subfolder that has a registry of its own. Nothing in the tree goes uncompiled.

**Only one direction is checked, and it was measured.** `pub mod missing;` with
no `missing.rs` is a compile error -- `rustc` reports `E0583` immediately and
more clearly than this could. An orphan `.rs` file that no registry declares
produces **no error and no warning at all**. Silence is the whole failure, so
silence is all this looks for.

`pub` is not required here: a private `mod name;` compiles the file just as
well, and being compiled is the concern. `module-registry` is the rule that
wants `pub`. An inline `mod name { ... }` declares no file and does not count.
`main.rs` counts as a registry beside `lib.rs`, so a file declared only from the
entry point is not reported.

| offence | correction |
|---|---|
| `beta_tests` is not declared here, so its file is never compiled | add `pub mod beta_tests;` to `tests/all_tests.rs` |

Reported against the **registry**, not the orphan -- the orphan is a perfectly
good file and the edit that fixes it is one line somewhere else. An unparseable
registry silences the rule for that directory rather than reporting every file
beside it; `readable-source` reports the registry itself.

**Does not catch:** a file declared through `#[path = "..."]`, which reads as
undeclared -- which is why `declared-by-name` forbids that attribute outright, so
this can only be reached by a repository that skipped it. A file the walker never
reached, including anything under
`--exclude`. And `#[cfg(...)]`-gated declarations count as declarations, which
is right for "is it ever compiled" and wrong for "is it compiled in this
configuration".

## `module-registry`

A `lib.rs` or `mod.rs` outside `tests/` is an index of the modules beneath it,
and holds nothing else: the header, the crate's inner attributes,
`extern crate alloc;`, and `pub mod` declarations.

Inner attributes need no exception -- `syn` keeps `#![no_std]` on the file
rather than among its items, so a no_std crate root passes without the rule
knowing which attributes exist. `extern crate alloc;` is the one non-`mod` item
allowed: a no_std crate has to say it somewhere and the crate root is where it
belongs. `pub` is required, because a private `mod` hides part of the crate's
shape from the file whose job is to state it.

The sharpest thing it catches is the **re-export shim** -- `pub use` in a
registry -- which these standards forbid outright and which forms in exactly
this file.

| offence | correction |
|---|---|
| the import `use std::ffi::OsString;` | move the import into a module of its own |
| the function `run` | *(same)* |
| the module `hidden` (private) | *(same)* |
| the inline module `alpha` | *(same)* |

`tests/` is left to `tests-layout`, which asks a different question of the same
filenames and gives a different answer about a private `mod`.

**Does not catch:** whether the declarations are *complete* or *ordered* -- a
`lib.rs` omitting a module that exists on disk passes, the same gap
`tests-layout` has. It says nothing about `main.rs`, which is an entry point
rather than an index and legitimately holds code.

## `named-subject`

A source file is named after its subject.

The candidates are the types the file implements, as `single-implemented-type`
counts them: a `struct` or `enum` declared in the file with behaviour there -- an
object. A record or data enum with value-trait impls is a declared type, not an
implemented one (amended 2026-10-25, [R023](ADRs/R023-ADR-NamedSubjectRule.md)). A file with none is named after one of the traits and types it
declares instead, traits first, since a trait declares behaviour and a data type
does not. A trait beside an implemented type is that type's companion and not a
candidate.

**Named after** means the file's stem is the type's name, underscores and case
aside, or its last whole words. The words in front are usually the crate's:
`loopback/src/driver.rs` holding `LoopbackDriver` reads right where it stands,
and so does `listener.rs` holding `UdpEiListener`. A type's name splits at its
capitals, a run of capitals being one word, so `http_server.rs` is named after
`HTTPServer`. Only the front may be left out: `protocol_observer.rs` holding
`Observer` claims more than the type says, and `dex.rs` is not named after
`Index`.

One offence per file, against the first candidate's declaration, listing every
candidate:

| offence | correction |
|---|---|
| `` `listener.rs` is named after none of the types it implements: `UdpListenerTask` `` | rename the file to `udp_listener_task.rs`, or rename `UdpListenerTask` after the file |
| `` `cluster_query_types.rs` is named after none of the traits and types it declares: `QueryRequest`, `QueryResponse` `` | rename the file to `query_request.rs`, or rename `QueryRequest` after the file |

A file with two implemented types, one of them named for it, is
`single-implemented-type`'s, which reports the other, and this rule is silent.

Exempt: `lib.rs`, `main.rs`, `mod.rs` and `build.rs`, named for their role in the
package, and `tests/`, `benches/`, `examples/` and `src/bin/`, named for what they
exercise or run. A file of functions and constants alone has nothing to be named
after.

**Does not catch:** whether a name is a good one -- `data.rs` holding `MetaData`
is named after it. Only the stem is read, so `udp/listener.rs` holding
`TcpListener` passes. A trait beside an implemented type is not checked, and a
type declared by a macro is invisible.

## `distinct-tuple-elements`

A tuple in a return type repeats no element type. **No function in `src/` may
return a type holding a tuple with two elements of the same type.**

`-> (u64, u64)` returns two numbers and says nothing about which is which, and a
caller that swaps them still compiles. Most tuples are not like that: in
`(PathBuf, u64)` the types say which element is which and a swap does not
compile. The rule asks only about the narrow case, two elements of one type,
where position is the only thing telling them apart.

The return type is walked as the other signature rules walk it -- through
references, tuples, slices, arrays and angle-bracketed generic arguments -- so
`Option<(Instant, Instant)>` and `Vec<(usize, usize)>` are reported, private
functions as much as public ones, since a private function's callers can swap
its results as easily. The outer tuple is found first; one offence per function.

Types are compared as written, with lifetimes and needless whitespace dropped and
nothing resolved: `&'a str` and `&'static str` are one type, and `(Height, u64)`
passes even where `Height` aliases `u64`. An alias that names what a value means
is the cure for the ambiguity, not a way around it.

Left alone: tuples of distinct types; a returned callback's parameter list,
`impl Fn(u8, u8) -> u8`, which is its contract; and trait impl methods, whose
signature is the trait's -- a trait of the author's own is reported at its
declaration.

| offence | correction |
|---|---|
| `` `bounds` returns `(u64, u64)`, whose `u64`s only their position tells apart `` | `` return a struct whose fields say which `u64` is which `` |

`tests/` is exempt.

**Does not catch:** a tuple inside an `impl Trait` or `dyn` bound, such as
`impl Iterator<Item = (u64, u64)>`; parameter lists with two arguments of one
type, which have the same problem on the way in; two types that convert into each
other silently; and anything a macro generates.

## `leading-constants`

A source file reads header, imports, constants, then everything else. **No
module-level `const` or `static` in `src/` may be declared after an item that is
neither an import nor a constant.**

A test file already reads in one order; a source file had none for its
constants, and the common shape parked one beside its first reader, so a file's
numbers could not be found without reading all of it. Module-level items are
order-independent in Rust -- a constant can be read before its declaration -- so
where one sits is pure layout, and a placement a tool can enforce and repair.

The first item that is neither an import nor a constant leads the rest of the
file: a struct, enum, trait, impl, function, type alias, union, macro or inline
module. Imports, `extern crate` and `mod` declarations are not judged here --
their order is `ordered-imports`' and rustfmt's -- and an inline module is one
item, whose contents are not looked at. The constants group is every constant
before the leader, in the order written; sorting it is not asked. One offence
per file, at the first constant out of place.

| offence | correction |
|---|---|
| `` `LIMIT` is declared after `Widget`; constants come straight after the imports `` | `` move it, and every constant below `Widget`, straight after the imports, or run `--fix` `` |

`--fix` moves every misplaced constant -- whole line ranges from `syn` spans,
with its attributes and the comment directly above it -- to the end of the
constants group, or straight after the imports when there is none; every other
line keeps its place and its bytes, and the blank lines around the group and
where a constant left become one. It declines three kinds of file, and their
offence says so, ending *"by hand: `--fix` leaves alone"* and the reason:

- a file with a `macro_rules!`, whose textual order decides what a later item
  can call;
- a constant, or the leader, sharing a line with another item, which cannot be
  moved as lines;
- a file whose opening comment runs into its leader with nothing above it, where
  the header cannot be told from the leader's own comment.

Registries (`lib.rs`, `mod.rs`) and `tests/` are exempt.

**Does not catch:** associated constants, which belong to their impl; constants
inside an inline module or a function body; and anything a macro generates.

## `shared-constants`

A module-level constant is private, or public and shared from a constants file.
**A module-level `const` in `src/` is private, or `pub` in a constants file and
read by two or more other files of the workspace.**

A constant has two honest states, as a method does under `public-or-private`.
It is one file's, private and read where it is declared; or it is a fact
several files share, and then its home is none of its readers but a file of
constants a reader finds by name.

- **A constants file** holds imports, constants, statics and type aliases, and
  nothing else -- no struct, enum, trait, impl, function or macro. Its name is
  not prescribed; the correction suggests `<topic>_constants.rs`.
- **Read by** is a name match across every member of the workspace, `tests/`
  included: a path, an import, a pattern, a macro's tokens. A declaration is not
  a read. A run scoped to one member still counts the others' readers.
- **Restricted visibility** -- `pub(crate)`, `pub(super)`, `pub(in ...)` -- is an
  offence on its own.
- **Statics** are runtime state, living with their owner, and **associated
  constants** are their type's: both are left alone. An inline module is not
  descended into.
- **A library whose constants other repositories read** cannot be judged from
  inside one; it skips the rule in `stern4rust.toml`: `[package.<name>] skip =
  ["shared-constants"]`.

| offence | correction |
|---|---|
| `` `LIMIT` is public, and no other file reads it `` | `make it private, or delete it if nothing reads it` |
| `` `LIMIT` is public, and only `node/src/pool.rs` reads it `` | `move it into node/src/pool.rs and make it private` |
| `` `LIMIT` is read here and by `node/tests/pool_tests.rs`, from a file that is not a constants file `` | `move it into a constants file ..., or make it private if node/tests/pool_tests.rs can do without it` |
| `` `LIMIT` is read by 2 other files, from a file that is not a constants file `` | `move it into a constants file -- imports, constants, statics and type aliases only --, such as <topic>_constants.rs` |
| `` `LIMIT` is `pub(crate)`; a constant is private, or public and shared `` | `make it private, or pub and shared from a constants file` |

Registries (`lib.rs`, `mod.rs`) and `tests/` are exempt.

**Does not catch:** same-named constants in different modules, which a name
match conflates -- a reader of one counts for the other; a constant read through
a glob import alone, or built by a macro; statics and associated constants, by
decision.

## `ordered-impl-functions`

An inherent impl block lists its functions in a fixed order. **Constructors
first, fewest parameters first; then every `pub fn`; then every other function
-- each group alphabetical, constants and types ahead of them all.**

- **A constructor** is a function with no receiver whose return type names
  `Self` or the impl's type, directly or wrapped: `Self`, `Result<Self, E>`,
  `Option<Store>`, `(Self, Vec<Outcome>)`. Its visibility does not matter.
  Constructors with as many parameters as each other are alphabetical.
- **A `pub fn`** is any function written `pub`, `const`, `async` and `unsafe`
  alike. Everything else is the rest: private functions, and restricted ones
  where `public-or-private` is not adopted.
- **Alphabetical** is byte by byte, a raw identifier without its `r#`. Two
  functions of one name -- `cfg`-gated twins -- stay adjacent, as written.
- **Associated constants and types** come before every function, in the order
  written.

Where a function sat was decided by whoever wrote it; in a repository written
mostly by agents the author changes every session, so narrative order drifts.
A fixed order is the same in every session, takes the decision out of every
change, and keeps a new function's diff to the lines it adds.

| offence | correction |
|---|---|
| `` `impl Bookkeepers` is out of order: `catch_up` belongs before `cluster` `` | `` list constructors first, fewest parameters first, then its `pub` functions, then the rest, each alphabetical, its constants and types ahead -- or run `--fix` `` |

One offence per block, at the impl: a single insertion can displace every
function after it. Trait impls keep the trait's order and are left alone, and
`tests/` is exempt.

`--fix` reorders every block out of order, moving whole members -- each with its
attributes, doc comments and the comment directly above it -- and changing only
the lines between the block's braces: members one blank line apart, constants
and types none, a comment before the first member kept first and one after the
last kept last. It declines a block, which keeps its offence, ending *"by hand:
`--fix` leaves alone"* and the reason, when it holds a macro invocation among
its items, two members on one line or on a brace's line, or a comment standing
free between two functions. `rustfmt` does not reorder impl items, so the order
is never undone by the formatter.

**Does not catch:** trait impls; whether a long impl should be split; and
functions a macro generates.

## `declared-by-name`

A module is declared by name: `mod alpha;` reaches `alpha.rs` or `alpha/mod.rs`,
and nothing else decides which file that is. `#[path = "..."]` on a `mod` is an
offence, anywhere in the package.

This is not a rule about taste. It is the one attribute that makes another rule
here give a **confident wrong answer**: `registry-completeness` resolves
declarations by convention, so a file reached through an explicit path is
reported as never compiled when it compiles perfectly well. That rule accepted
the gap on the grounds that the house standard forbids `#[path]` -- a convention
nothing enforced until now.

It applies package-wide rather than to registries alone. The standard names
`all_tests.rs` because that is where the temptation is; the harm is the same
wherever the attribute appears.

| offence | correction |
|---|---|
| `` `mod alpha` is reached through `#[path = "elsewhere/other.rs"]`, so the file it declares cannot be found from its name `` | move `elsewhere/other.rs` to `alpha.rs` beside this file and drop the `#[path]` attribute |

`#[cfg_attr(unix, path = "...")]` is deliberately left alone -- a platform-gated
module is the one honest use of the attribute, and reporting it would accuse
correct code.

**Does not catch:** a `cfg_attr`-gated path, by decision, which
`registry-completeness` would still misread on the platform where it applies.
Nor a `#[path]` produced by a macro, nor whether the file it points at exists --
that is `rustc`'s `E0583`.

See [R018](ADRs/R018-ADR-DeclaredByNameRule.md).

## `ordered-imports`

Imports in `src/` run in alphabetic order, on the pairs where the alphabet is
the authority.

`test-file-structure` has asked this of `tests/` since 0.2.0 and nothing asked
it of the source tree -- which is where `imported-paths` routinely *adds* lines,
with nothing saying where a new one lands.

**The stand-downs are the design.** `cargo fmt` runs first in the gate and sorts
`self`, `super`, `crate` and uppercase-initial paths by rules of its own, so
demanding the alphabet there writes a file **no edit can make green**: each run
undoes the last. The rule asks `ImportPath` -- the same seam
`test-file-structure` uses -- rather than deciding again.

**Pairs it does judge are compared on the parsed path, not the line as
written.** A line ends in `;` (0x3B), which loses to any digit or letter, so
`aaa::select` compared as text sorts after `aaa::select4`; a line may open with
`pub `, whose `p` beats the `u` of `use`, so every re-export sorted above every
import. rustfmt compares segments and does neither. The path is what follows
the `use` keyword: a visibility -- `pub`, `pub(crate)`, `pub(in ...)` -- and an
attribute sharing the line decide nothing, as they decide nothing to rustfmt.

Case is read as a *shape* rather than as a first letter: the initial, and
whether the segment is all capitals. `WAL_V2_MAGIC` and `WalRecord` both open
with a capital and the style editions still disagree about them -- 2021 orders
`WalRecord` first, 2024 `WAL_V2_MAGIC` -- so a screaming-case segment beside a
camel-case one stands down like any other case divergence. Segments sharing a
shape are still judged, because `ALPHA_TWO` against `ZETA_ONE`, `Alpha` against
`Zeta` and `alpha` against `zeta` were each measured to sort identically under
2021, 2024 and a plain sort.

**Within one shape, a pair the editions order apart stands down too.** 2021
compares bytes; 2024 version-sorts, comparing numbers by value, putting an
underscore before everything and reading a raw identifier without its `r#`. So
`item2` against `item10`, `x_9` against `x_10`, `a_b` against `aB` and `rad`
against `r#ref` each sort one way under one edition and the other under the
other, and are left to `cargo fmt`. A pair the two order alike -- `select`
against `select4` -- is still judged.

A block ends where lines stop being consecutive, so a blank line or a comment
separates two imports and the first of a block is compared with nothing.

| offence | correction |
|---|---|
| `` `use aaa_crate::Alpha;` is out of alphabetic order; it follows `use zzz_crate::Zed;` `` | move `use aaa_crate::Alpha;` above `use zzz_crate::Zed;` |

**Does not catch:** any pair `cargo fmt` decides -- measured on this crate, that
is **56% of adjacent import pairs in `src/`**, because a source file usually
leads with a `crate::` block while a test file never does. So more than half of
what the rule appears to check, it does not. Nor grouping: whether `std`,
external crates and `crate::` are separated at all, or in what order those
blocks appear. Nor imports inside inline modules or macros.

See [R019](ADRs/R019-ADR-OrderedImportsRule.md).

## `workspace-dependencies`

A workspace declares its dependencies once, in the root, and every member takes
them from there with `.workspace` notation.

**Three requirements, one check.** The root holding every reference, each member
using `.workspace`, and no member declaring its own are the same requirement:
`cargo` refuses to build a `foo = { workspace = true }` the root does not
declare, so only the middle one needs code. The same split
[R009](ADRs/R009-ADR-RegistryCompletenessRule.md),
[R014](ADRs/R014-ADR-PureTraitsRule.md) and
[R016](ADRs/R016-ADR-PairedTestFileRule.md) each found before it.

Read from the TOML rather than from `cargo metadata`, because the question is
*how* a dependency was written and resolution erases exactly that. All three
tables count -- `dependencies`, `dev-dependencies`, `build-dependencies` -- since
a member pinning its own `proptest` splits the workspace as surely as a runtime
dependency does. Intra-workspace path dependencies are included.

| offence | correction |
|---|---|
| `` validation/Cargo.toml declares `node` in [dependencies] rather than taking it from the workspace `` | add `node` to [workspace.dependencies] in the root manifest, and write `node = { workspace = true }` here |

A package that is **not** a workspace has no root to centralise into, so the rule
says nothing -- the silence `tests-layout` keeps about a package with no tests
tree, not the `(not configured)` state.

**Does not catch:** whether the root's `[workspace.dependencies]` is tidy -- an
entry nothing references is invisible. Nor version drift within the root, nor
`[patch]`, `[replace]` or target-specific tables, nor whether a member needs the
dependency at all.

See [R021](ADRs/R021-ADR-WorkspaceDependenciesRule.md).

## `distinct-dev-dependencies`

A `[dev-dependencies]` entry gives the tests something `[dependencies]` does
not: a crate, a feature, or a crate that is optional there.

The tests already have every crate `[dependencies]` names, so an entry naming
one again, written the same way and asking for nothing more, does nothing --
and nothing else says so: cargo accepts it, and cargo-shear looks for unused
dependencies, not repeated ones. Read from the TOML, in every package,
workspace or not.

**A repeat that adds something is left alone**, because a dev-dependency is the
only way cargo gives the tests it: a feature production must not ship -- a
`tokio` repeated with `test-util` -- the default features the dependency turns
off, or a crate that is optional there. Turning default features *off* in the
dev entry adds nothing; features unify.

**Matched on the key.** Cargo refuses one package under two keys and one key for
two sources, so a renamed dependency repeats under its own key like any other.
A `[target.'cfg(...)'.dev-dependencies]` entry is judged against
`[dependencies]`, which covers every target, and against that target's own
dependencies, compared as written; an untargeted dev entry beside a targeted
dependency gives the tests the crate everywhere else, and is left alone.

**A pair written unlike is left alone**: one taken from the workspace and one
spelled out, or two version requirements. In a workspace,
`workspace-dependencies` reports the spelled-out one; once it is fixed, the
pair is judged.

| offence | correction |
|---|---|
| `` core/Cargo.toml declares `clap` in [dev-dependencies] as well as in [dependencies], and adds nothing to it `` | remove `clap` from [dev-dependencies]: the tests already have it from [dependencies] |

Reported at line 1 of the manifest, as `workspace-dependencies` is.

**Does not catch:** a pair written unlike, by decision; two spellings of one
target, compared as written; a build dependency repeating a dependency, a graph
of its own; a dev-dependency nothing uses, which is cargo-shear's.

See [R039](ADRs/R039-ADR-DistinctDevDependenciesRule.md).

## `spdx-matches-manifest`

Every file's `SPDX-License-Identifier` says what the manifest's `license` says.

`header` compares a header against a text file and nothing else, so an SPDX line
disagreeing with `Cargo.toml` passes it. This rule takes its expected value from
**the package being judged** rather than from a flag -- which is why it needs no
`--header-file` to hold, and why it can catch a file in a repository that has no
header file at all.

The header is the comment block a file opens with: everything before the first
line that is neither blank nor a `//` comment. An SPDX line below that declares
nothing.

| offence | correction |
|---|---|
| `` src/widget.rs carries no `SPDX-License-Identifier:`, so nothing ties it to the `MIT` the manifest declares `` | add `// SPDX-License-Identifier: MIT` to the header, or correct the manifest |
| `` src/widget.rs declares `Apache-2.0` where the manifest declares `MIT` `` | change the header to `// SPDX-License-Identifier: MIT`, or correct the manifest |

Both corrections end **"or correct the manifest"**: the rule knows the two
disagree, not which is right.

A manifest naming no `license` leaves the rule nothing to work from, so it is
**not applied** rather than offended -- named in the report, as the header rule
is.

**Does not catch:** a licence stated only in prose, which reads as a *missing*
identifier rather than a contradicting one. Nor whether the licence is correct,
nor the copyright holder or year. A workspace whose packages declare different
licences leaves the rule unconfigured.

See [R020](ADRs/R020-ADR-SpdxMatchesManifestRule.md).

## `paired-test-file`

A `tests/<path>/<X>_tests.rs` names the source file it exercises, and that file
exists. The counterpart of `tests/a/b_tests.rs` is `src/a/b.rs`, matched **by
path rather than by name alone** -- a test file in the wrong directory is as
unpaired as one whose source is gone.

This is the other side of the pairing from `twin4rust`, which starts at a source
file and looks for its test. Nothing asked the reverse, and a test file outlives
the module it was named for **silently**: it still compiles, still runs, still
passes, and its name now points at nothing.

`all_tests.rs` is exempt -- it ends in `_tests.rs` but is a registry, and would
resolve to `src/all.rs`. `_proptest_tests.rs` is exempt because a property-test
suite is a second suite for a module it does not name, so its stem resolves to a
file nobody meant to write.

| offence | correction |
|---|---|
| `` tests/state/etheram_state_ibft_tests.rs is named for src/state/etheram_state_ibft.rs, which does not exist `` | rename it after the source file it exercises, or delete it if that file is gone |

The correction does **not** say "create the missing file". Measured against a
real tree, every unpaired file tested something real under a name that had
drifted, so the file to create is never the answer.

**It assumes the package is mirrored.** A *harness* crate -- one whose `src/` is
apparatus and whose `tests/` are scenarios named after behaviours rather than
files -- is not, and every one of its test files is reported.
`--skip paired-test-file` is the answer there, and a skipped rule is named as
skipped in the report, so it cannot be mistaken for a pass.

**Does not catch:** whether the name is *honest* -- `widget_tests.rs` beside
`widget.rs` containing tests for something else entirely passes. Nor anything in
a `_proptest_tests.rs` file, by decision. Nor a source file with no test at all,
which is `twin4rust`'s direction. Nor a module that was emptied rather than
removed.

See [R016](ADRs/R016-ADR-PairedTestFileRule.md).

## `test-file-name-postfix`

A file under `tests/` holding at least one test is named `<X>_tests.rs`.

The name is what pairs a test file with the source file it exercises, and that
pairing is the basis of the whole mirrored layout. It was enforced from one side
only: `twin4rust` starts at a source file and looks for its test, so a file full
of tests under any other name was invisible to every tool in the family --
`tests-layout` cared only that a registry existed, `registry-completeness` only
that the file was declared, `test-file-structure` only about the order inside
it, `test-naming` only about the function names.

**One direction only.** Holding a test obliges the name; a `_tests.rs` file
holding none is a different failure with a different fix, and is not this rule.

A test is a function whose attribute's last path segment is `test`, so
`#[tokio::test]` counts. The walk descends into inline modules.

| offence | correction |
|---|---|
| `` tests/rules/widget.rs holds 2 test(s) but its name does not end in `_tests.rs`, so nothing pairs it with the source file it exercises `` | rename it `tests/rules/widget_tests.rs` |

The correction names the exact path, and `expected` carries the same string for
a consumer of the JSON report. The offence sits at line 1, because the file's
name is what is wrong rather than any one test in it.

**Two exemptions, both load-bearing.** `src/` is exempt because a `#[test]`
there is already `test-free-source`'s offence and renaming would not fix it --
that file has to *move*. Registries are exempt because a `#[test]` in an
`all_tests.rs` or `mod.rs` is already `tests-layout`'s, and `mod.rs` cannot be
renamed at all. In both cases this rule's correction would be wrong.

**Does not catch:** an **orphan** -- `banana_tests.rs` with no `banana.rs`
behind it passes, because `<X>` is never resolved against the source tree. That
gap stays open on `twin4rust`'s blind side. Nor a `_tests.rs` file holding no
tests, by decision; nor tests generated by a macro, which never reach the syntax
tree; nor whether the name matches the *right* source file.

See [R015](ADRs/R015-ADR-TestFileNamePostfixRule.md).

## `tests-layout`

A tests folder is reached through exactly one door, and every door must exist.

- exactly one `tests/all_tests.rs`; one lower down is a file with a misleading
  name that no `pub mod` will ever reach
- a `mod.rs` in **every** folder on the way down, not only those directly
  holding a file — an intermediate folder is a folder too, and a gap there hides
  everything beneath it
- both registry kinds hold nothing but the header and `pub mod` declarations

A declaration is a declaration whether or not it is `pub`; a private `mod name;`
compiles that file just as well, and being compiled is the whole concern. An
inline `mod name { ... }` is not a declaration — it is code hiding in the one
file a reader scans expecting a list.

The failure this rule exists for is silent by construction: **a test that is
never compiled cannot fail.**

| offence | correction |
|---|---|
| a tests folder has no `all_tests.rs` | create `tests/all_tests.rs` with the header and one `pub mod` line per file in `tests/` |
| a tests subfolder has no `mod.rs` | create `<path>` with the header and one `pub mod` line per file in that folder |
| only `tests/all_tests.rs` is a registry | rename it to `mod.rs`, or delete it and declare its contents from `tests/all_tests.rs` |
| the constant `X` does not belong in a registry | move the constant `X` out of the registry into the file that needs it |

**Does not catch:** it verifies a registry *exists*, not that its declarations
are *complete* — that is `registry-completeness`. `#[cfg(...)]`-gated
declarations are treated as ordinary ones.
