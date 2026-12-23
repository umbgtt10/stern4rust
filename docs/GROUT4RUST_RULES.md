# grout4rust rules

Thirteen rules of grout4rust -- the design of a workspace: how a dependency comes
in, and what a type lets out. Each is independent and names itself in the
report. This is the reference; the reasoning behind each one is in its ADR,
numbered as it was when the three tools were one. [RULES.md](RULES.md) says
which rule is whose, what every rule carries -- a correction and an explanation
-- and what every tool shares: what is not walked, and the output.

`cargo grout4rust --rules` prints these, in text or with `--format json`, without
scanning anything.

| rule | ADR | needs configuration |
|---|---|---|
| `readable-source` | [R004](ADRs/R004-ADR-ReadableSourceRule.md) | no |
| `injected-time` | [R034](ADRs/R034-ADR-InjectedTimeRule.md) | no |
| `records-and-objects` | [R035](ADRs/R035-ADR-RecordsAndObjectsRule.md) | no |
| `record-home` | [R037](ADRs/R037-ADR-RecordHomeRule.md) | no |
| `injected-dependencies` | [R038](ADRs/R038-ADR-InjectedDependenciesRule.md) | no |
| `constructor-injection` | [R041](ADRs/R041-ADR-ConstructorInjectionRule.md) | no |
| `single-implemented-type` | [R007](ADRs/R007-ADR-SingleImplementedTypeRule.md) | no |
| `owned-functions` | [R024](ADRs/R024-ADR-OwnedFunctionsRule.md) | no |
| `pure-traits` | [R014](ADRs/R014-ADR-PureTraitsRule.md) | no |
| `returned-mutations` | [R022](ADRs/R022-ADR-ReturnedMutationsRule.md) | no |
| `owned-state` | [R042](ADRs/R042-ADR-OwnedStateRule.md) | no |
| `immutable-returns` | [R028](ADRs/R028-ADR-ImmutableReturnsRule.md) | no |
| `implemented-in-one-file` | [R026](ADRs/R026-ADR-ImplementedInOneFileRule.md) | no |
| `typed-errors` | [R030](ADRs/R030-ADR-TypedErrorsRule.md) | no |

`readable-source`, the first row, is the engine's and every tool's: a file a
tool cannot read is reported under it by whichever tool met it, so no tool can
pass a file it never judged. Its section is in
[STERN4RUST_RULES.md](STERN4RUST_RULES.md#readable-source).

## `single-implemented-type`

A source file outside `tests/` holds at most one type that carries behaviour: at
most one `struct` or `enum` that is both **declared in the file** and **has
behaviour** in it -- an object, as `records-and-objects` defines one. Records
and data enums are unlimited -- plain data is not a subject, and a file's payload
types belong beside the subject that uses them, where `record-home` puts them.

Both halves do work. *Declared here*, so an `impl Display for SomeoneElsesType`
does not make this file that type's home. *Has behaviour*: an inherent method
other than a getter, a plain constructor or a `with_` step, or an impl of a trait
outside the value traits -- `Display`, `From`, `Default` and the rest of that
fixed list are how a record prints and converts, and leave it a record. Inherent
and trait impls are behaviour alike; `#[derive(...)]` is not an impl block in the
syntax tree and correctly does not count. (Amended 2026-10-25,
[R007](ADRs/R007-ADR-SingleImplementedTypeRule.md).)

The subject is the implemented type the file is named after, wherever it stands
in the file -- `WireClientRequest` in `wire_client_request.rs` -- and every other
one is reported, so the offence names the type to move. Named after is read as
`named-subject` reads it, so `UdpListener` is the subject of `listener.rs`. A
file with no type named for it takes the first as its subject. The walk descends into inline modules, since
wrapping a second subject in `mod detail { ... }` changes nothing a reader cares
about.

| offence | correction |
|---|---|
| `ColumnWidths` is a second type with an impl block; this file's subject is already `ReportPrinter` | move `ColumnWidths` and its impl blocks into `column_widths.rs` |

`tests/` is exempt: a test file legitimately holds several fakes that each carry
an impl block, which is the shape `test-file-structure` asks for.

**Does not catch:** size. One type with forty methods satisfies this completely
-- that is `crap4rust`'s question. It says nothing about free functions, and does
not treat a `trait` with default method bodies as a subject -- `pure-traits`
covers the other half of that gap. Nor does it ask whether the file is named
after its subject; `named-subject` does.

## `owned-functions`

A file with a subject owns its functions: a source file that declares a struct,
an enum or a trait, or holds an impl block, holds no free function.

A free function is any `fn` outside an impl block or a trait -- at module level,
inside an inline module, or nested in another function's body, so that hiding a
helper inside a method is no way out. The subject is the one
`single-implemented-type` and `named-subject` read: the implemented type named
for the file, else the first; else the type an impl block is for; else a
declared type, then a trait.

| offence | correction |
|---|---|
| `` `border` is a free function in a file whose subject is `Widget` `` | move `border` into `impl Widget` as an associated function |
| `` `checksum` is a free function in a file whose subject is `Widget` `` | move `checksum` into a file of its own, or into `impl Widget` if it belongs there |
| `` `init` is a free function in a file whose subject is `UdpStackFactory` `` | move `init` into a file of its own |

The correction reads the file. A function the subject's impl calls, or whose body
names the subject, is offered the impl; one that touches neither is offered a
file of its own first. Beside a trait only a file of its own is offered, since
holding the function would take a default body and `pure-traits` forbids one.

Left out: a function something other than the author requires to be free -- an
attribute whose last segment is `alloc_error_handler`, `entry`, `exception`,
`export_name`, `interrupt`, `main`, `no_mangle`, `panic_handler`, `pre_init`,
`proc_macro`, `proc_macro_attribute`, `proc_macro_derive` or `task`, also inside
`#[unsafe(...)]`, or an `extern "..."` function -- and `main` in an entry file
(`main.rs`, `src/bin/`, `examples/`, `benches/`). `#[cfg(test)]` items are
`test-free-source`'s. `tests/`, `lib.rs`, `mod.rs` and `build.rs` are exempt.

A file of functions alone has no subject and is left alone: moving a helper into
one separates it from the type, which is what the rule asks.

**Does not catch:** whether the fix is a good one -- a private associated
function satisfies it exactly as an extracted struct does. Functions generated by
a macro are invisible, and so are closures stored in statics.

## `pure-traits`

A trait declares; it does not implement. **No method in a `trait` declaration in
`src/` may have a default body.**

A default reads as a convenience and works as a decision nobody made. The
implementor that says nothing about a method is indistinguishable from the one
that considered it and found the default right, and the question of which you are
looking at cannot be answered by reading either file. Make the body a declaration
and every implementor has to answer, in its own file, where the answer is.

The second half of the requirement -- that every implementor implements every
method -- **needs no rule**. With no body to fall back on, `rustc` rejects an
incomplete impl with `E0046`, immediately and more precisely than this tool
could. Only the half the compiler is silent about is checked here, which is the
same split [R009](ADRs/R009-ADR-RegistryCompletenessRule.md) made.

Only methods are reported. An associated type and an associated constant may
carry a default: neither is behaviour, so neither lets an implementor inherit a
decision while appearing to have made one.

| offence | correction |
|---|---|
| `` `Collection::is_empty` has a default body, so an implementor that says nothing about it cannot be told from one that chose it `` | move the body into each implementor |

The offence names the method rather than the trait, because a trait with three
defaults is three separate edits landing in three different sets of files.

`tests/` is exempt: a test file declares traits to stand in for real ones, and a
stand-in with a body is the shape those fakes are supposed to have.

**Does not catch:** a **blanket impl**, which puts one body behind every
implementor at once and is an `Item::Impl` rather than an `Item::Trait` -- a
trait emptied of defaults can have all of them restored this way and the rule
will say nothing. Nor a default inherited from a supertrait in another crate, nor
whether a removed body was moved into the implementors or simply deleted --
`rustc` guarantees each implementor has *a* body, not the right one. Anything
inside a macro is invisible, as everywhere else in this tool.

## `returned-mutations`

A function returns its output; it does not write it through a `&mut` parameter.
**No parameter of a function in `src/` may have a type that is, or structurally
contains, a mutable reference.**

A `&mut T` argument is an output dressed as an input: the caller hands in a place
for the function to write, and the call's real result is the edit it leaves
behind rather than the value it returns. The reader of the signature cannot tell
what comes back without reading the body, and the caller has to build the
destination before there is anything to put in it. Returning the value makes the
output something the signature names and the caller owns.

The type is walked through references, tuples, slices, arrays and
angle-bracketed generic arguments, so `(&mut A, B)` and `Vec<&mut T>` are both
reported. Every offending parameter is reported separately, because each is its
own edit.

Four things are left alone, each because the edit does not live there:

- **The `&mut self` receiver.** It carries no parameter type, so it falls out of
  the check by shape. A method mutating the thing it belongs to is the point of a
  method.
- **Trait impl methods.** `impl Display for X` takes `&mut Formatter` because
  `Display` says so, and no implementor can change that. Where the trait is the
  author's own, the `&mut` is reported once, at the declaration -- the one place
  changing it is both possible and enough. The same split as `pure-traits` and
  `registry-completeness`.
- **Callback contracts.** `impl FnMut(&mut T)` and `fn(&mut T)` describe the
  callback's parameter list, not this function's, so the walk stops at a
  parenthesised `Fn`-trait argument and at a bare function pointer.
- **A plain constructor storing the borrow.** `new(protocol: &'a mut T) -> Self`
  whose whole body is `Self { protocol }` writes nothing through its argument; it
  keeps it, and the writes come later through `&mut self`. A component that
  borrows its owner for one call is built this way. A constructor that does
  anything else with its parameters is judged like any other function.
  ([R022](ADRs/R022-ADR-ReturnedMutationsRule.md), amended 2026-10-25) The
  field that stores the borrow is reported instead, once, by `owned-state`
  ([R042](ADRs/R042-ADR-OwnedStateRule.md)).

| offence | correction |
|---|---|
| `` `render::out` is a `&mut` parameter, so its result is written through an argument instead of being returned `` | `` return the new value instead of writing it through `&mut out` `` |

`tests/` is exempt: a test file hands a fake a `&mut` to stand in for a real
collaborator, and a stand-in shaped that way is what those fakes are for.

**Does not catch:** interior mutability -- `&Cell<T>`, `&RefCell<T>`,
`&Mutex<T>` mutate through a shared reference the rule never sees; raw `*mut T`
pointers; a `&mut` inside an `impl Trait` or `dyn` bound such as
`impl Iterator<Item = &mut T>`; a `&mut` reaching a function through a generic,
as `fn f<W: Write>(w: W)` called with `&mut buf`; and anything a macro
generates. Only the signature is read, so a `&mut` parameter the body never
writes is still reported -- the signature still says the call writes through it.

## `owned-state`

A type owns the state it changes; it does not hold another's by `&mut`. **No
field of a struct in `src/`, nor of an enum's variant, may have a type that is,
or structurally contains, a mutable reference.**

A field holding a `&mut` borrow lets the type change state another type owns,
for as long as it holds it. Repeated, the shape is a context record that every
piece of a split type borrows mutably: each can change every field, and the
order of the writes is the only contract between them, so the split moved code
into files without separating it. `returned-mutations` refuses the `&mut`
parameter that brings such a borrow in, but leaves alone a plain constructor
that only stores it; the stored borrow is reported here, once, at the field.

The type is walked as `returned-mutations` walks a parameter's, so
`Option<&'a mut T>` and `(usize, &'a mut T)` are reported. Named fields, tuple
fields and enum variants are read, inline modules included, each offending field
reported on its own and named by where it sits: `Router::protocol`, `Route::1`,
`Step::Apply::0`.

Left alone: `&'static mut`, as `immutable-returns` leaves it -- a static handed
over once, with no other type's state behind it; a callback's contract,
`fn(&mut T)` or `Box<dyn FnMut(&mut T)>`; `#[cfg(test)]` items and `tests/`.
([R042](ADRs/R042-ADR-OwnedStateRule.md))

| offence | correction |
|---|---|
| `` `Router::protocol` holds a `&mut` borrow, so state another type owns is changed through this one `` | let one type own that state; hold a shared borrow or a value, and return the change for the owner to apply |

**Does not catch:** interior mutability -- `&RefCell<T>`, `&Cell<T>`,
`&Mutex<T>`, `Rc<RefCell<T>>`; raw `*mut T` pointers; a borrow reaching a field
through a type parameter, as `struct Holder<T> { held: T }` instantiated with
`&mut Parts`; a `&mut` inside an `impl Trait` or `dyn` bound; unions; and
anything a macro generates.

## `immutable-returns`

A function does not hand out a mutable reference. **No function in `src/` may
have a return type that is, or structurally contains, a mutable reference.**

`&mut self` is the one channel through which the house standard lets a type
change. A function returning `&mut T` opens a second one, owned by whoever holds
the reference: the caller changes the type's internals without going through any
of its methods, and every invariant the type keeps holds only while nobody uses
what it lent. `returned-mutations` stops a mutation coming in through a
parameter; this rule stops one going out through a return value.

The return type is walked as `returned-mutations` walks a parameter's -- through
references, tuples, slices, arrays and angle-bracketed generic arguments -- by the
same `MutableReferenceSearch`, so `Option<&mut T>` and `(usize, &mut [T])` are
both reported. One offence per function.

Three things are left alone:

- **`&'static mut`.** A static handed over once -- the `StaticCell` shape an
  embedded executor needs for its stack resources -- has no type behind it to
  lend. The search passes over it but still looks inside it, so a borrow it
  points at is found.
- **Trait impl methods.** `DerefMut`, `IndexMut`, `AsMut` return `&mut` because
  the trait says so. Where the trait is the author's own, it is reported once, at
  the declaration.
- **Callback contracts.** A returned `impl FnMut(&mut T)` says what the caller's
  closure receives, not what this function lends.

| offence | correction |
|---|---|
| `` `total_mut` returns a mutable reference, so its caller can change what it lends without going through its methods `` | `` return the value, or give the type a method that makes the change `` |
| the same, for `-> &mut Self` | `` take and return `self` by value instead of `&mut Self` `` |

`tests/` is exempt.

**Does not catch:** interior mutability handed out -- `&RefCell<T>`, `&Cell<T>`,
an `Rc<RefCell<T>>` -- which mutates through a shared reference; raw `*mut T`
pointers; a `&mut` inside an `impl Trait` bound such as
`impl Iterator<Item = &mut T>`; and anything a macro generates.

## `implemented-in-one-file`

A type's inherent impl lives in one file. **No type may have inherent `impl`
blocks in two or more files of its package.**

`single-implemented-type` keeps a file to one implemented type and
`named-subject` names the file after it; nothing kept a type to one file. Rust
accepts an inherent impl in any file of the crate, so a type that grew could be
continued file after file, each passing both rules and the whole a subject no
file names -- and, privacy being per module, everything those files share had to
be `pub(crate)` or `pub(super)`.

The whole package is read at once. A type is the last segment of the path an
impl is for, nothing resolved: `impl<T> Store<T>`, `impl Store<u8>` and
`impl crate::store::Store` are all `Store`. Trait impls are not counted, and
impls inside inline modules are. One offence per type, at its declaration -- or,
with none in the package, at its first impl -- naming every file.

A name declared in two or more files is read as alternatives -- platform types a
`#[cfg]` chooses between, or unrelated types sharing a name -- each implemented
beside its own declaration, and reported only when an impl sits in a file
declaring none of them.

| offence | correction |
|---|---|
| `` `Store` is implemented in 2 files: `src/store.rs`, `src/store_queries.rs` `` | `` move every `impl Store` into `src/store.rs`, or split `Store` into types of their own `` |
| `` `Flash` is declared in 2 files and implemented in 1 that declares neither: `src/flash_ops.rs` `` | `` move each `impl Flash` beside the declaration it is for, or give the types that share the name names of their own `` |

Where two or more of the implementing files are ones a `#[cfg]` selects -- on the
file's `mod` declaration or one above it, as `#![cfg(...)]` at its top, or on the
impl itself -- the correction is *"put the contract in a trait in `traits/` and
give each platform its own implementing type"*. With no declaration in the
package, it is to move the impls into one file.

`tests/` is exempt.

**Does not catch:** a type implemented in one file and declared in another,
which is allowed; a type reached through an alias, which is a second name; `mod`
declarations inside an inline module, whose gates are not followed; and impls a
macro generates.

## `typed-errors`

A library's public functions fail with an error type of their own. **No public
function of a library target may return a `Result` whose error is a `String`, a
`&str` or a boxed `dyn ...Error`.**

`Result<T, String>` makes a failure a sentence. A caller can print it and do
nothing else, telling one failure from another means comparing text, and a test
pinning a failure path pins its wording, so a reworded message breaks a test
that was right. An error type of the crate's own -- an enum, a variant per way
to fail -- lets a test match the failure it means and a caller handle one and
pass the rest.

- **Public** is a `pub fn`, a `pub` method of an inherent impl, and every method
  of a `pub` trait, reported at the trait's declaration. Trait impls are the
  trait's.
- **The library target** is `src/lib.rs` and every file its module declarations
  reach, as `name.rs` or `name/mod.rs`. A binary's files -- `src/main.rs`,
  `src/bin/`, and the modules only they declare -- end on a terminal and are
  left alone, and so is a package with no `src/lib.rs`.
- **The error** is found wherever the `Result` sits in the return type -- in an
  `Option`, in a `Vec` -- as a path ending in `Result` with two type arguments.
  An alias with one, `io::Result<T>`, names its error elsewhere.
- **A library only in form** -- a system-test harness, an `xtask` with a
  `lib.rs` -- skips the rule in `stern4rust.toml`: `[package.<name>] skip =
  ["typed-errors"]`.

| offence | correction |
|---|---|
| `` `read` fails with a `String` `` | `give the crate an error enum its callers and tests can match` |

`tests/` is exempt.

**Does not catch:** an error type with one variant holding a `String`, a string
in a costume; `anyhow::Error`, or an alias such as `anyhow::Result<T>` hiding
the error type; `Option` where a failure has more than one cause; and panics,
which `clippy`'s `unwrap_used`, `expect_used` and `panic` lints are for.

## `injected-time`

Time reaches production code through a port. **In the library target, no
function may read a clock, wait on a timer or race one, unless it implements a
port: a trait the package or a dependency declares.**

A test may not wait on real time (`timeless-tests`), so code with a timeout is
testable only through a clock it was handed -- and a protocol core that reads
none is what a deterministic simulation or a model checker needs. Nothing kept
either from being lost to the next change reaching for `Instant::now()`.

- **The calls** are `timeless-tests`' clocks, waits and races, resolved through
  the file's imports. Randomness is left alone: it is another input, and another
  port.
- **Production code** is the library target -- `src/lib.rs` and what its module
  declarations reach -- outside test functions and `#[cfg(test)]`: free
  functions, inherent methods, a standard trait's methods, through inline
  modules.
- **A port** is a trait the package declares in its `src/`, matched by an
  impl's last segment, or a dependency's, its origin read through the file's
  imports -- a family's core crate declares the ports its runtimes implement.
  Its impls are the adapters a test replaces, and its own default bodies a
  test's implementation overrides; both are left alone. The standard library's
  traits are no seam: `impl Display` reading the clock is reported, and so is a
  bare prelude name such as `Iterator`. An origin the rule cannot tell counts
  as a port.
- **A binary's files** -- `src/main.rs`, `src/bin/`, the modules only they
  declare -- are the composition root, where the real clock is chosen, and are
  left alone, as is a package without a library.
- **Adopted as a guard on a core.** A runtime workspace skips it at its root,
  and the packages meant to be time-free take it back with a section stating
  their own list, `[package.node] skip = []`.

| offence | correction |
|---|---|
| `` `expired` reads the clock with `Instant::now`; take time through a port the package declares, so a test can drive it `` | `declare a trait for the clock or timer it needs, implement it with the real one in an adapter and inject it -- or, for a timer that only marks a deadline, take the deadline in as an event the caller feeds` |

`tests/` is exempt; it is `timeless-tests`'.

**Does not catch:** time inside a dependency, which reads the clock or times out
on its own; time a macro generates; randomness, by decision.

## `records-and-objects`

Every struct is a record or an object, and each has one shape. **In `src/`, a
record with a field that is not `pub`, a record with accessors and an object
with a field that is not private are offences.**

Privacy earns its keep where there is behaviour to protect: a type with methods
can hold an invariant between its fields and change their representation behind
them. A struct with no behaviour has no invariant of its own -- its fields are
its contract -- and accessors around them add code, tests and files and protect
nothing.

**Behaviour** is an inherent method that is none of these, or an impl of a
trait outside the value traits:

- **A getter** takes `&self` and nothing else, and its whole body reads one
  field: `self.f`, `&self.f`, `&*self.f`, or `.clone()`, `.as_ref()`,
  `.as_deref()`, `.as_str()`, `.as_slice()`, `.as_path()`, `.to_vec()`,
  `.to_string()` or `.to_owned()` on it.
- **A plain constructor** has no receiver, returns `Self` or the type, and its
  whole body is `Self { a, b }`, `Type { a: a, b: b }` or `Self(a, b)` with
  every field a parameter.
- **A `with_` step** takes `self` by value and one parameter, and its whole body
  is `Self { field, ..self }`.
- **The value traits** are `Clone`, `Copy`, `Debug`, `Display`, `Default`,
  `PartialEq`, `Eq`, `PartialOrd`, `Ord`, `Hash`, `From`, `TryFrom`, `FromStr`,
  `AsRef`, `Error`, `Serialize`, `Deserialize`, `Send` and `Sync` -- a fixed
  list, not configuration.
- **A derive is not behaviour:** a derived impl is generated from the fields, so
  it keeps no invariant they don't -- `#[derive(Parser)]` leaves a struct a
  record.

**A record** has no behaviour: every field `pub`, no getter, no plain
constructor, no `with_` step; it is built by literal, a wide one with
`..Default::default()`. **An object** has some: every field private,
`pub(self)` counting as private, with getters, constructors and steps as it
needs them, and no setters. A constructor that validates, computes or fills a
default is behaviour. An impl counts wherever in the package it is, so the rule
reads the package at once.

| offence | correction |
|---|---|
| `` `Export` is a record with a private field `data`; a record's fields are public `` | `make it pub: a struct with no behaviour has no invariant to keep` |
| `` `Config` is getter-only -- 16 getters, 16 `with_` steps and no behaviour `` | `delete the getters and steps, make the fields pub and build it by literal` |
| `` `Store` is an object exposing `size` and `items`; an object's fields are private `` | `make them private: give a reader a getter and a builder a constructor` |

One offence per struct, at its name, naming the fields -- all of them up to
three, the first two and a count beyond, a tuple struct's by position. A record
with private fields and accessors is reported once, as getter-only. Enum
variants' fields are public by the language and are not this rule's. `tests/`,
`benches/` and `#[cfg(test)]` code are exempt: test support is not an API.

**Does not catch:** shared mutability behind a getter -- `&RefCell<T>`,
`&Mutex<T>`; an object's getters nobody needs; a record that should have an
invariant -- once a constructor checks it, the struct is an object.

## `record-home`

A record or a data enum lives where its consumers put it. **In `src/`, a record
or data enum is `pub` in a file named after it, or private inside the one file
that uses it.**

Nothing else decides it. A record shared by five files may sit in one of them,
and a record only one file uses may have a file of its own: both pass every
other rule, so which one a codebase gets would be taste.

- **A data enum** is an enum with no behaviour, by `records-and-objects`'
  definition. An enum with behaviour is an object, and
  `single-implemented-type`'s.
- **A user** is a file of the workspace, other than the declaring one, that
  names the type -- in code, in a macro's tokens, in a signature, in a `use` --
  tests and other crates included; and the declaring file itself, where its
  code other than the declaration and the type's impls names it.
- **The public API** is what another crate can be handed: the signature of a
  `pub fn`, of a `pub` type's `pub` method and of a `pub` trait's methods; the type of a
  `pub` field of a `pub` struct; a `pub` enum's variants; a `pub` alias,
  `const` or `static`.

The home, first match wins:

1. **Named in the public API** -- `pub`, in a file of its own.
2. **Used nowhere** -- `pub`, in a file of its own: it exists for consumers
   this tool cannot see.
3. **Used by two or more files, or by one outside the crate's `src/`** -- a
   test, another crate -- `pub`, in a file of its own.
4. **Used by one file of `src/`** -- private, inside that file; its fields stay
   `pub`.

**A file of its own** is named after the type, as `named-subject` reads
"named after". A binary target -- `src/main.rs`, `src/bin/` -- is no other
crate's to reach: its types have no consumer outside it, and it has no public
API, so a same-named type elsewhere in the workspace is only a name.

| offence | correction |
|---|---|
| `` `LogLine` is used by 3 files but declared in `src/parser.rs` `` | `move LogLine into src/log_line.rs and make it pub` |
| `` `LogLine` is used by 3 files but is not `pub` `` | `make it pub` |
| `` `Window` is used only by `src/scheduler.rs` but has a file of its own `` | `move Window into src/scheduler.rs and drop its pub` |
| `` `Window` lives in its only consumer, `src/scheduler.rs`, but is `pub` `` | `drop its pub: no other file uses it` |
| `` `Verdict` is named in the crate's public API but declared in `src/report.rs` `` | `move Verdict into src/verdict.rs and make it pub` |

One offence per type, at its name. Only types declared at the top of a file are
judged; `tests/`, `benches/` and `#[cfg(test)]` code are exempt.

**Does not catch:** a consumer in another repository that the public API does
not name -- a record internal to a library that another repository names is told
to go private, and fails loudly there; two types sharing a name, counted as one,
which errs toward `pub` in a file of its own.

## `injected-dependencies`

A type does not build its own dependencies. **In `src/`, a field declared as a
trait receives only what the caller passed in.**

A field declared as a trait is a seam: the type promises its part can be
swapped. A constructor that builds the part itself closes the seam -- the type
is testable only through some other constructor, and the dependency is hidden
from every caller of this one. Parts are built where they are composed: `main`,
a builder, a test.

- **A field declared as a trait** has a type that is, or wraps in `Box`, `Rc`,
  `Arc`, `Option`, `Vec` or a reference, a `dyn Trait`, or a type parameter
  bounded -- inline or in a `where` clause -- by a trait outside the value
  traits and the value markers.
- **A value marker** is a trait some member of the workspace declares with no
  items, its every supertrait a value trait or another value marker:
  `trait PeerId: Copy + Eq + Debug + Send {}`. A parameter bounded by one is an
  identifier or a quantity the type carries, as one bounded by the value traits
  themselves is; it opens no seam. A trait no member declares is not one.
- **Passed in** is a parameter, as it is or as `Some(p)`, `Box::new(p)`,
  `Rc::new(p)`, `Arc::new(p)`, `p.clone()`, `Rc::clone(&p)`, `Arc::clone(&p)`
  or `p.into()`, or a parameter's field; `None`, `Vec::new()` or `vec![]`; or a
  local bound to any of these, by name or by destructuring -- a local shadows
  the parameter it is named after, and a name rebound from itself reads its
  earlier binding; or what only repackages these: `p?`, an `into_*`
  conversion of one, or a function of the type's own -- `Self::validated(p)`
  -- handed nothing else. Any other method on a parameter, `settings.reporter()`,
  builds.
- **Judged:** every constructor -- no receiver, a return type naming `Self` --
  and every `Default`, `From` and `TryFrom` impl, for the fields it fills and
  for what it hands another constructor of its type; and every
  `self.field = ...` in any other method.
- **A builder is not judged.** A type with a `build(self)` returning another
  type exists to choose and assemble parts; its product's constructor is
  judged.

| offence | correction |
|---|---|
| `` `App::new` builds `StdoutReporter` for `reporter`, a field declared as a trait `` | `take it as a parameter and build it where the parts are composed: main, a builder, a test` |
| `` `App::new` passes `CargoPackageResolver`, which it built, to `App::with_deps` `` | `make with_deps the constructor and compose the parts in main` |
| `` `Storage::reset` assigns `FlashRegistry::current()` to `flash`, a field declared as a trait `` | `take the replacement as a parameter` |

One offence per field and method, at the first value it builds -- a field
filled in two branches is one offence, not two. `tests/`, `benches/` and
`examples/` are exempt: a test is a composition root.

**Does not catch:** a concrete collaborator built inside -- the rule judges the
seams a type declared, not whether it should have declared one; a dependency
used without being stored; a builder in name only.

## `constructor-injection`

A dependency enters a type through its constructor. **In `src/`, no method or
function takes one on each call.**

A part handed in on every call is a collaborator the type never declares: its
constructor hides it, every caller must find one, and nothing says the same
part comes each time. Taken once, at construction, it sits in one signature,
and that constructor is the test seam.

- **A dependency** is a parameter whose type is a seam, as
  `injected-dependencies` reads one -- a `dyn Trait`, an `impl Trait` or a type
  parameter bounded by a trait, inline or in a `where` clause, as it is or
  wrapped in `Box`, `Rc`, `Arc`, `Option`, `Vec` or a reference -- bounded by at
  least one trait that says what a part does. A value trait or a value marker
  does not; nor does a closure or a future (`Fn`, `FnMut`, `FnOnce`, `Future`),
  an algorithm handed in; nor a conversion, an iteration or a byte stream
  (`Into`, `IntoIterator`, `Iterator`, `DoubleEndedIterator`,
  `ExactSizeIterator`, `Borrow`, `ToString`, `Read`, `Write`, `BufRead` and
  their async forms, serde's `Serializer` and `Deserializer`), the data itself
  on its way; nor `?Sized` or `Unpin`; nor a container the workspace declares
  -- a trait with an associated `Item`, as `Iterator` has --, nor a trait
  another crate declares that `stern4rust.toml` names in `data-traits`, such as
  egui's `Numeric`.
- **A record that holds a dependency carries it.** A struct with no behaviour
  and no build, with a field that would be a dependency as a parameter, is
  judged as the dependency it holds wherever it is handed -- whichever member
  of the workspace declares it.
- **Judged:** every inherent method and associated function, every free
  function, and every method a trait declares. A trait's implementations follow
  its signature and are judged at the declaration; one of a trait another crate
  declares is that crate's.
- **Not judged, as they compose:** a constructor -- no receiver, a return type
  naming `Self` or the type --; a builder's methods; a factory -- a function
  whose return type holds, anywhere, a dependency or a type that holds one --
  through its fields, however deep --, so
  `-> Box<dyn Coordinator>`, `-> Result<Node, Failure>` and a step
  `with_reporter(self, ..) -> Self` on a type holding its reporter --; a
  parameter its body hands into what it builds -- a struct literal's field, an
  argument to a type's function or a variant (`Node::spawn(peer, transport)`),
  a builder's `with_*` step, a moving closure's capture -- where the function
  returns a type that could hold it: one the workspace does not declare
  (another crate's, an alias, a type parameter) or a closure, not a standard
  value or a type of the workspace holding no dependency -- or, where the part
  went into another crate's type, a returned type that holds that type through
  its fields, however deep (`PadrinoScheme { padrino: Padrino::new(observer) }`);
  `main` and a function marked `main` or `task`.

| offence | correction |
|---|---|
| `` `Scanner::scan` takes the dependency `tree` (`SourceTree`) on each call `` | `take it in a constructor and keep it in a field; compose the parts in main, a builder or a test` |
| `` `Door::handle` takes the dependency `observer` (`Observer`) on each call `` | `let each implementation take it in its constructor and keep it in a field` |
| `` `Door::judged` takes `context` (`Context`), which holds the dependency `verifier`, on each call `` | ``hand `verifier` to a constructor and keep only data in `Context` `` |

The second correction is a trait's declaration's. One offence per parameter.
`tests/`, `benches/` and `examples/` are exempt: a test is a composition root.

**Does not catch:** a closure capturing a collaborator; a concrete object
handed in on each call, which is not a seam; a global; a short-lived object
built around a borrowed part on each call; a part handed to a function of
another crate's type that returns another crate's type, where a build and a
use read alike. A container another crate declares is data only where
`data-traits` names it. A part handed on inside a macro's arguments, which are not
read, is reported as taken.
