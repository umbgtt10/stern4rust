# shuck4rust rules

Seven rules of shuck4rust -- the tests of a workspace and their reach: how each
test is written, and what calls each public item. Each is independent and names
itself in the report. This is the reference; the reasoning behind each one is in
its ADR, numbered as it was when the three tools were one. [RULES.md](RULES.md)
says which rule is whose, what every rule carries -- a correction and an
explanation -- and what every tool shares: what is not walked, and the output.

`cargo shuck4rust --rules` prints these, in text or with `--format json`, without
scanning anything.

| rule | ADR | needs configuration |
|---|---|---|
| `readable-source` | [R004](ADRs/R004-ADR-ReadableSourceRule.md) | no |
| `arrange-act-assert` | [R017](ADRs/R017-ADR-ArrangeActAssertRule.md) | no |
| `test-file-structure` | [R002](ADRs/R002-ADR-TestFileStructureRule.md) | no |
| `timeless-tests` | [R033](ADRs/R033-ADR-TimelessTestsRule.md) | no |
| `public-or-private` | [R025](ADRs/R025-ADR-PublicOrPrivateRule.md) | no |
| `test-naming` | [R012](ADRs/R012-ADR-TestNamingRule.md) | no |
| `tested-public-api` | [R013](ADRs/R013-ADR-TestedPublicApiRule.md) | no |
| `behaviour-tests` | [R040](ADRs/R040-ADR-BehaviourTestsRule.md) | no |

`readable-source`, the first row, is the engine's and every tool's: a file a
tool cannot read is reported under it by whichever tool met it, so no tool can
pass a file it never judged. Its section is in
[STERN4RUST_RULES.md](STERN4RUST_RULES.md#readable-source).

## `test-file-structure`

A test file reads top to bottom in one order: header, imports, constants,
helpers, tests. Each group alphabetical -- constants, helpers and tests
case-insensitively, imports on their path, as `ordered-imports` compares them.
Imports and constants run together; helpers and tests are separated by exactly
one blank line.

The split is between lists and bodies rather than between imports and the rest.
Imports and constants are both runs of one-line declarations, read by scanning
down a column: a blank line between each entry doubles the height of the list
and tells the reader nothing about it. Helpers and tests are multi-line bodies,
where the gap is the only thing marking where one ends and the next begins.

The count is exact in both directions, so two blank lines between constants is
an offence for the same reason zero between tests is.

**The packing is applied per section, not per constant**, and the "runs of
one-line declarations" argument is not true of every constant. A constant whose
value spans lines is packed against its neighbour like any other, so two
multi-line fixtures meet with no boundary between them; and a constant
introduced by a comment has that comment folded into it, so the comment runs on
from the constant above and reads as a trailing note on it. Constants whose
values are continued across indented lines are unaffected in practice. See
[R002](ADRs/R002-ADR-TestFileStructureRule.md) for the cost and the refinement
that would separate the cases.

`Helpers` is defined by **exclusion** — whatever is neither an import, nor a
constant, nor a test. That is what keeps the set of item kinds closed: a
`struct`, an `impl`, a type alias and a plain `fn` are all helpers, so a kind
nobody has thought of yet lands where a reader would put it.

Applies to `tests/` only, and skips `all_tests.rs` and `mod.rs` — those are
registries, and demanding a blank line between each `pub mod` would make the one
file whose whole job is to be scannable the hardest to scan. Their shape is
`tests-layout`'s business.

**Imports whose order rustfmt decides are left alone.** rustfmt sorts `self`,
`super` and `crate` ahead of every other path, and treats case as significant in
*opposite* directions at the two levels: an uppercase-initial crate sorts behind
every lowercase one (`Bbb::gamma` after `zzz::last`), while an uppercase-initial
segment later in a path sorts ahead of its lowercase siblings
(`serde_json::Value` before `serde_json::from_str`). None of that matches the
alphabet. Demanding the alphabet there would make the file unsatisfiable rather
than merely wrong, since `cargo fmt` runs first and writes the other order back.

So the check stands down, and the decision is **per pair** rather than per
import: where the two paths first differ, if the segments there are of different
case, rustfmt decides. Keying it on an import's first segment alone was a bug --
`use serde_json::Value;` beside `use serde_json::from_str;` share theirs and part
company at the second, which left a file no edit could make green. Everything
else is still ordered.

Two shapes trigger it: a shared helper inside the tests tree, reached as
`use crate::support::builders::a_widget;`, and a same-crate pair diverging by
case. A pair the style editions order apart -- `item2` against `item10`, `a_b`
against `aB` -- stands down for the same reason; `ordered-imports` describes it.

**An attributed import is named, sorted and quoted by its `use` line.** An
item's span opens at its first attribute, so `#[cfg(unix)]` above
`use std::os::unix::ffi::OsStrExt;` used to be the import's name: it sorted by
attribute text, above every plain `use`, and the offence quoted the attribute.
`cargo fmt` sorts a gated import by its path under both style editions, its
attributes -- however many -- carried with it, so the two could never agree. The
import is read by the same function `ordered-imports` uses; its block still
starts at the attribute, so spacing and the reported line are unchanged.

**Imports are compared on their parsed path, not on the line as written** --
the 0.10.4 fix to `ordered-imports`, which this rule now shares through
`ImportPath::in_order`. As text, the trailing `;` (0x3B) put `aaa::select4`
above `aaa::select`, and the `p` of a leading `pub ` put every re-export above
every `use`; rustfmt compares segments and does neither.

| offence | correction |
|---|---|
| a `constant` follows a `helper` | move \`X\` up above the helpers |
| `X` is out of alphabetic order | move \`X\` above \`Y\` |
| expected N blank line(s) before `X` | leave exactly N blank line(s) between \`Y\` and \`X\` |

**Does not catch:** it judges shape, not content. The AAA convention —
`// Arrange`, `// Act`, `// Assert` inside a body, and the
`<method>_<description>_<outcome>` naming pattern — is not checked. A file that
does not parse reports nothing here; `readable-source` reports it instead.

## `public-or-private`

An item is `pub` or private, a method included. **No item in `src/` may be
`pub(crate)`, `pub(super)`, `pub(self)` or `pub(in ...)`.**

`fn` is a type's implementation and `pub fn` its contract, which
`tested-public-api` holds to a test. The restricted forms are a third state that
falls between the gates: not private to the file, not an entry point
`tested-public-api` counts, and out of reach of a test in `tests/`, which compiles
as another crate. They usually exist because something outside the type's file
needs the method -- most often a type whose impl is spread over files.

A restricted type is the same third state: no test reaches it, so what it does
is tested only through something else.

**What it judges,** inline modules included:
- **a method** of an inherent impl, and an impl's associated constants and types;
- **a struct, enum, union, trait, trait alias or type alias**, and a union's
  fields;
- **a free function, a static, a module**, and what a foreign block declares;
- **an import** and an `extern crate`;
- **a constant** in an inline module.

**What another rule judges alone,** so that nothing is reported twice: a
constant at a file's top level (`shared-constants`), a struct's field
(`records-and-objects`), and everything but a method in `lib.rs` or `mod.rs`
(`module-registry`). A trait impl's items take the trait's visibility. One
offence per item, at its name -- an import's at its `use`.

A method's correction reads the package's call sites, matched on name and arity
-- the receiver not counted -- as `tested-public-api` matches them:

| when | correction |
|---|---|
| no other file calls it, or it is `pub(self)` | `` make it private: `fn` `` |
| another file calls it | `` make it `pub` and give it a test, or move the caller's need behind the type's public contract `` |
| its type's impl is spread over files | `` implement `RaftProtocol` in one file, as `implemented-in-one-file` asks: the restriction serves its spread over 13 files `` |

Any other item's correction reads the identifiers of the package's other files
under `src/`:

| when | correction |
|---|---|
| it is an import | `` make it private, and have each file that needs it import it from where it is declared `` |
| another file names it | `` make it `pub` and give it tests, or move the code that needs it into its file `` |
| no other file names it, or it is `pub(self)` | `` make it private: drop `pub(crate)` ``, as written |

| offence |
|---|
| `` `election` is `pub(crate)` in `impl RaftProtocol`; a method is `pub` or private `` |
| `` `Words` is `pub(crate)`; a struct is `pub` or private `` |
| `` `LIMIT` is `pub(crate)` in `impl Store`; an associated constant is `pub` or private `` |

`tests/` is exempt.

**Does not catch:** what `shared-constants`, `records-and-objects` or
`module-registry` would report in a package that skips that rule; an item
declared inside a function's body; an item a macro generates; an item of the
same name in another file, which the correction takes for a use; and a `pub`
item that should have been private, which `tested-public-api`, for a function,
and review judge.

## `arrange-act-assert`

A test reads `Arrange`, then one or more `Act`/`Assert` pairs, with a blank line
separating the sections.

Every marker expands into the phases it names, and the expanded sequence must be
`Arrange` followed by one or more `Act`, `Assert` pairs. The merged forms expand
identically to the separate ones, so one check covers every legal shape:

| written | expands to |
|---|---|
| `// Arrange` `// Act` `// Assert` | Arrange, Act, Assert |
| `// Arrange & Act` `// Assert` | Arrange, Act, Assert |
| `// Arrange` `// Act & Assert` | Arrange, Act, Assert |
| `// Arrange & Act & Assert` | Arrange, Act, Assert |

and the same check rejects an Act with no Assert, an Assert with no Act, a test
with no markers, and an Arrange **dropped rather than merged** -- a bare
`// Act` first is an offence, because the merged form exists to say so.

A marker may carry **trailing prose** after `--`, `:` or `.`; all three are
established style. A marker ends on a **word boundary**, so `// Actually this
needs explaining` is prose. Comment lines above a marker are **folded into it**,
so a marker documented over two lines is not a spacing offence.

| offence | correction |
|---|---|
| `` `new_empty_collection_is_empty` reads Act, Assert; a test is `Arrange` followed by one or more `Act`/`Assert` pairs `` | label the sections `// Arrange`, `// Act` and `// Assert`, merging adjacent ones as `// Arrange & Act`, `// Act & Assert` or `// Arrange & Act & Assert` |
| `` `// Act & Assert` in `a_method_call_on_bare_self…` is not preceded by a blank line `` | put a blank line before `// Act & Assert` |

The markers are comments, and `syn` discards comments -- so this rule reads
lines, and **skips every line a literal occupies**, taken from the token stream.
Without that it reports this repository's own Rust-in-a-raw-string fixtures: a
naive scanner finds seven offences here that are all string literals.

**Does not catch:** whether a section does what it says -- an `// Assert` block
that asserts nothing passes. Nor a **stray or duplicated marker**, since several
`Act`/`Assert` pairs are legal and a copy-pasted `// Act` cannot be told from a
second pair. Nor tests generated by a macro, nor anything outside `tests/`.

See [R017](ADRs/R017-ADR-ArrangeActAssertRule.md).

## `test-naming`

A test's name has at least three underscore-separated parts, following
`<method>_<conditions>_<result>`.

A test's name is the only part of it anybody reads at the moment it matters:
`cargo test` prints names, not bodies, and `scores_good` says nothing about what
broke. A name with fewer than three parts cannot carry a method, a condition and
a result, whatever its words are.

The rule reads the name and **nothing else**, which is a deliberate retreat.
Three earlier versions tried to verify the leading part was the method actually
under test -- by looking in the body, then through the test file's helpers
transitively, then against the mirrored source file. Measured across 1559 tests
in eight repositories, all three accused correct code, and counting underscores
instead took 592 offences down to 5. See
[R012](ADRs/R012-ADR-TestNamingRule.md).

| offence | correction |
|---|---|
| `` `scores_good` has fewer than 3 parts, so it cannot say what it calls, under what conditions, and with what result `` | rename it `<method>_<conditions>_<result>`, starting with the method `scores_good` calls |

Only `#[test]` functions under `tests/` are judged. A helper beside them is not a
test; `all_tests.rs` and `mod.rs` are registries.

**Does not catch:** whether the first part is the method under test -- the whole
point of the retreat, and answered from the other end by `tested-public-api`. Nor
whether the name is *true*, nor whether the body asserts anything: a three-part
name on an empty test passes. `foo_bar_baz` passes. Tests generated by a macro
are invisible.

## `tested-public-api`

Every public entry point declared in `src/` is called by at least one test.

Two shapes count: a free `pub fn` and a `pub fn` in an inherent impl.

**Neither half of a trait counts.** A method implementing a trait has no
visibility of its own and is reached through the trait rather than named; a
method a trait *declares* is not an implementation at all, so there is no
behaviour behind it to test. Counting declarations while excusing implementations
demanded a fake per trait whose only purpose was to be asserted against.

Matched on **name and arity**. Types and parameter order are not checked and
cannot be without type inference, which this tool does not do. Call sites are
gathered from macro token streams as well as parsed expressions, and that is
load-bearing: a Rust test puts its assertion in `assert!` or `assert_eq!`, whose
contents never become syntax, so skipping them would report the best-tested code
as untested. See [R013](ADRs/R013-ADR-TestedPublicApiRule.md).

| offence | correction |
|---|---|
| `` `with_fixed` is public but no test calls it with 1 argument(s) `` | call `with_fixed` from a test, or stop exposing it if nothing outside needs it |

The correction offers two answers deliberately: an uncalled `pub fn` is as often
over-exposure as it is missing coverage.

**Does not catch:** whether the call *tests* anything -- a bare
`let _ = thing.method();` satisfies it. Matching by name and arity across the
whole test tree means the rule **under-reports**: two entry points sharing both
are indistinguishable, so a test calling one marks both. A call in a test helper
no test ever invokes still counts. Macro-generated entry points, derived methods
and trait impls are all outside its idea of an entry point.

## `behaviour-tests`

A test that names a record of its package exercises some behaviour of the
package.

A **record** is a type `records-and-objects` calls one that also writes no trait method by hand: its derives are the
compiler's, but a hand-written `fmt`, `from_str` or `from` is code a test can pin. Data enums count. **Behaviour** is
every other method the package writes -- an object's or a builder's, a trait impl's, a trait's default -- and every
free function in `src/`.

A test's calls are those of its body, of the helpers and local methods of its own file it calls, and inside the
arguments of the standard macros -- `assert!`, `assert_eq!`, `vec!`, `format!` and their family -- parsed as
expressions, or scanned as tokens where they are not. A call qualified by an object is behaviour and one qualified by
a record is not; a method call is behaviour when the package writes a method of that name. A macro outside the
standard family counts as behaviour: its expansion is never seen, and a test is not accused on a guess. See
[R040](ADRs/R040-ADR-BehaviourTestsRule.md).

| offence | correction |
|---|---|
| `` `default_counts_nothing` tests `ReceiptSummary` alone: it calls nothing of its package but a record's accessors and derived traits `` | test the behaviour that uses `ReceiptSummary`, and check there what this test checks |

**Does not catch:** a record's method sharing its name with any method the package writes counts as behaviour, so the
rule under-reports. A test naming no record is never judged, whatever it calls.

## `timeless-tests`

A test reads no clock and waits on no timer. **No function in test code may
read a clock, wait on a timer, race one, or draw unseeded randomness.**

A test whose verdict depends on how fast the machine is measures the machine,
and passes on one and fails on another. Whether a test is deterministic cannot
be read from syntax -- it can wait on a clock inside the code it calls --, but
whether the test itself reads one can, and that is the part its author
controls.

- **Test code** is `tests/`, `benches/`, and in `src/` the `#[cfg(test)]`
  modules and the functions carrying a test attribute. Every function in it is
  judged, test or helper.
- **A clock** is `Instant::now` -- `std`'s, Tokio's, `embassy_time`'s --,
  `SystemTime::now`, `chrono`'s `Utc::now` and `Local::now`, `time`'s
  `OffsetDateTime::now_utc` and `now_local`, and an `.elapsed()` read off one,
  which reads `now` inside; `.duration_since(earlier)` is arithmetic between two
  instants and reads none. **A wait** is `std::thread::sleep`,
  `tokio::time::sleep` and `sleep_until`, `async_std::task::sleep`,
  `embassy_time::Timer::after` and `at`. **A race** is `tokio::time::timeout`
  and `timeout_at`, `embassy_time::with_timeout` and `with_deadline`. **An
  unseeded draw** is `rand::thread_rng`, `rand::rng`, `rand::random` and
  `OsRng`.
- **Names are resolved through the file's `use` items** -- a path, a group, a
  rename, `self`, a glob --, so a bare `sleep` imported from `tokio::time` is
  Tokio's, and a function of the file's own called `sleep` is not. A macro's
  arguments are read where they parse as expressions; a string literal is data.
- **On Tokio's paused clock**, `#[tokio::test(start_paused = true)]`,
  `tokio::time` is virtual and let through. `std`'s clock and sleep are not.
- **One offence per function**, at its name, naming the first call. A
  `Duration` is a value and never an offence, and neither is a seeded generator.
- **A harness whose subject is real time** -- real clusters over real sockets,
  hardware -- skips the rule in `stern4rust.toml`: `[package.<name>] skip =
  ["timeless-tests"]`.

| offence | correction |
|---|---|
| `` `acquire_blocks` waits on a timer with `sleep`; a test's verdict must not depend on how fast the machine is `` | `wait for the event itself -- a channel, a barrier, a rendezvous of the parties --, run on Tokio's paused clock, or inject a clock into the code under test and drive it from the test; name a temp directory after the test, or let a temp-directory crate choose` |
| `` `shuffles` draws unseeded randomness with `rand::random`; a test's verdict must not depend on a draw it cannot repeat `` | `seed the generator, StdRng::seed_from_u64, so every run draws the same` |

**Does not catch:** time read inside the code a test calls -- that is
`injected-time`'s question; real concurrency, thread scheduling
and process start-up; other nondeterminism -- `HashMap` order, fixed temp paths
and ports, the network; time handed to a shell, and time a macro generates.
