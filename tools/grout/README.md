# grout4rust

A cargo subcommand that holds a Rust workspace to its design rules -- how a
dependency comes in, and what a type lets out -- and names every file that
breaks one.

It is one of three commands on one engine, from one repository:
[`cargo-stern4rust`](https://crates.io/crates/cargo-stern4rust) judges the shape
and the style of a workspace, `cargo-grout4rust` its design, and
[`cargo-shuck4rust`](https://crates.io/crates/cargo-shuck4rust) its tests and
their reach. They take the same arguments, report the same way and exit with the
same codes, and each is configured in a file of its own. The [stern4rust
README](https://github.com/umbgtt10/stern4rust#readme) is the manual for all
three -- the flags, `--fix`, baselines, the report, `--format json` and the exit
codes; this page is grout4rust's own: what it reads, and the rules it holds. See
[ADR-ThreeToolsOneEngine](https://github.com/umbgtt10/stern4rust/blob/main/docs/ADRs/ADR-ThreeToolsOneEngine.md).

> **Status: thirteen rules**, gated: grout4rust runs against its own repository
> on every build.

## Install

```bash
cargo install cargo-grout4rust
```

## Use

```bash
cargo grout4rust
cargo grout4rust --manifest-path path/to/Cargo.toml --package a --package b
cargo grout4rust --format json
cargo grout4rust --rules
```

Every flag of `cargo stern4rust` but `--header-file`, which is stern4rust's.
grout4rust mends nothing mechanically -- moving a dependency into a constructor
is a design decision -- so `--fix` changes no file.

| code | meaning |
|---|---|
| `0` | every rule satisfied |
| `1` | the tool could not run -- bad manifest, unknown package, a setting it does not read |
| `2` | at least one rule was broken |

## `grout4rust.toml`

Beside the manifest, with the keys every tool of the three reads --
`baseline`, `offence-threshold`, `rules`, `skip`, `exclude` and
`[package.<name>]` sections -- and one of its own:

```toml
data-traits = ["Numeric", "Widget"]
skip = ["injected-time"]

[package.runtime]
skip = ["typed-errors"]
```

`data-traits` names traits another crate declares whose parameters carry data
rather than a part -- egui's `Numeric`, a widget handed over to be drawn -- for
`constructor-injection`, which cannot read another crate's traits; a trait of
the workspace's own is read from its code.

A run discovers `grout4rust-baseline.json` beside the manifest, as stern4rust
discovers its own. A setting another tool reads -- `header-file`,
`max-files-per-directory`, `max-subfolders-per-directory` -- is refused, naming
whose it is, rather than ignored: a key that silently did nothing would look
exactly like one that worked.

## The rules

Each rule is independent, names itself in the report, and can be pointed at a
whole workspace or one package. Every one has an ADR recording why it exists,
what was rejected, and what it does **not** catch; the full reference is
[GROUT4RUST_RULES.md](https://github.com/umbgtt10/stern4rust/blob/main/docs/GROUT4RUST_RULES.md).

`readable-source`, the engine's, runs in every tool: a file a tool cannot read
or parse is reported under it by whichever tool met it, so no tool passes a file
it never judged. See [its
section](https://github.com/umbgtt10/stern4rust#readable-source) in the
stern4rust README.

### `single-implemented-type`

A source file outside `tests/` holds at most one type that carries behaviour —
one `struct` or `enum` that is both declared in the file and has an `impl`
block. Structs and enums *without* `impl` blocks are unlimited, so the payload
types a subject needs stay beside it. The offence names the type to move and the
file to move it to.
[R007](https://github.com/umbgtt10/stern4rust/blob/main/docs/ADRs/R007-ADR-SingleImplementedTypeRule.md)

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
[R024](https://github.com/umbgtt10/stern4rust/blob/main/docs/ADRs/R024-ADR-OwnedFunctionsRule.md)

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
[R014](https://github.com/umbgtt10/stern4rust/blob/main/docs/ADRs/R014-ADR-PureTraitsRule.md)

### `returned-mutations`

A function returns its output; it does not write it through a `&mut` parameter.
Any parameter in `src/` whose type is, or structurally contains, a mutable
reference is reported against that parameter, with the correction to return the
new value instead.

`&mut self` is left alone -- it is the one mutating channel the standard keeps.
So is a trait impl, whose signature is the trait's: where the trait is your own,
the `&mut` is reported once, at the declaration. A callback's own contract,
`impl FnMut(&mut T)` or `fn(&mut T)`, is not descended into. `tests/` is exempt.
[R022](https://github.com/umbgtt10/stern4rust/blob/main/docs/ADRs/R022-ADR-ReturnedMutationsRule.md)

### `owned-state`

A type owns the state it changes; it does not hold another's by `&mut`. Any
field of a struct in `src/`, or of an enum's variant, whose type is, or
structurally contains, a mutable reference is reported against that field, with
the correction to let one type own the state and return the change for it to
apply. The constructor that stores such a borrow is left to this rule, which
names the borrow once, where it lives. `&'static mut`, a callback's contract,
`#[cfg(test)]` items and `tests/` are left alone.
[R042](https://github.com/umbgtt10/stern4rust/blob/main/docs/ADRs/R042-ADR-OwnedStateRule.md)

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
[R028](https://github.com/umbgtt10/stern4rust/blob/main/docs/ADRs/R028-ADR-ImmutableReturnsRule.md)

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
[R026](https://github.com/umbgtt10/stern4rust/blob/main/docs/ADRs/R026-ADR-ImplementedInOneFileRule.md)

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
`tests/` is exempt. [R030](https://github.com/umbgtt10/stern4rust/blob/main/docs/ADRs/R030-ADR-TypedErrorsRule.md)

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

[R034](https://github.com/umbgtt10/stern4rust/blob/main/docs/ADRs/R034-ADR-InjectedTimeRule.md)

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
[R035](https://github.com/umbgtt10/stern4rust/blob/main/docs/ADRs/R035-ADR-RecordsAndObjectsRule.md)

### `record-home`

A record or a data enum lives where its consumers put it: `pub` in a file named
after it when the crate's public API names it, when nothing uses it, or when two
or more files -- or any test or other crate -- do; private, inside the one file
that uses it, otherwise. The declaring file's own code counts as a user,
consumers are counted across the workspace, and one offence per type, at its
name, says where it goes. An enum with behaviour is an object, and not this
rule's. [R037](https://github.com/umbgtt10/stern4rust/blob/main/docs/ADRs/R037-ADR-RecordHomeRule.md)

### `injected-dependencies`

A type does not build its own dependencies: in `src/`, a field declared as a
trait -- a `dyn Trait` or a trait-bounded type parameter, as it is or in a
`Box`, `Rc`, `Arc`, `Option`, `Vec` or reference -- receives only what the
caller passed in: a parameter, as it is or wrapped, shared, cloned or
converted, or `None`. Judged in every constructor, every `Default`, `From` and
`TryFrom` impl, everything a constructor hands another constructor of its type,
and every `self.field = ...` elsewhere. A builder, a type whose `build(self)`
returns another type, composes and is not judged.
[R038](https://github.com/umbgtt10/stern4rust/blob/main/docs/ADRs/R038-ADR-InjectedDependenciesRule.md)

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
[R041](https://github.com/umbgtt10/stern4rust/blob/main/docs/ADRs/R041-ADR-ConstructorInjectionRule.md)

## This library is not a public API

Depend on the binary. What is promised is the command: its exit codes and its
`--format json` report. See
[ADR-LibrarySurfaceIsNotAnApi](https://github.com/umbgtt10/stern4rust/blob/main/docs/ADRs/ADR-LibrarySurfaceIsNotAnApi.md).

## Licence

MIT -- see [LICENSE](https://github.com/umbgtt10/stern4rust/blob/main/LICENSE).
