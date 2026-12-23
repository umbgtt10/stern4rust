# R042-ADR-OwnedStateRule

- **Status:** Proposed, 2026-12-23 -- built, measured, not released
- **Date:** 2026-12-23

## Context

[R022](R022-ADR-ReturnedMutationsRule.md) refuses a `&mut` parameter: an output dressed as an input. Its amendment of
2026-10-25 leaves alone a plain constructor that stores its `&mut` unchanged in a field, written for one component
that borrows its owner for the length of one call. The borrow then lives in the field, where no rule looks.

By 2026-12-23 that exception carried a design of its own. Measured over the family's repositories that day, one
protocol workspace held 46 such fields over five context records -- one record behind 26 of them, each touching one
to six of its eleven fields -- and another held 8, all over its protocol type; the platform, the simulator, the
bookkeepers, the tools and the embedded repositories' pushed mains held none. Splitting a large type into pieces
that each store `&'a mut Parts` moves its code into files without separating it: every piece can still change every
field, and the order of the writes is the only contract between them. The rule refused the coupling in a function's
signature and let it through as soon as the borrow was stored.

The owner, 2026-12-23: "At some point we need to prevent this context object sharing among multiple parties. It
leads to bad design and is only a workaround."

## Decision

**A type owns the state it changes: no field of a struct in `src/`, nor of an enum's variant, may have a type that
is, or structurally contains, a mutable reference.**

- **The walk** is R022's, through references, tuples, arrays, slices and generic arguments, so `Option<&'a mut T>`
  and `(usize, &'a mut T)` are reported. Named fields, tuple fields and enum variants are read, inline modules
  included.
- **Reported at the field**, one offence per field, named by where it sits: `Router::protocol`, `Route::1`,
  `Step::Apply::0`. Giving each field's state back to its owner is a separate edit.
- **Left alone:** `&'static mut`, as [R028](R028-ADR-ImmutableReturnsRule.md) leaves it -- a static handed over once,
  the shape an embedded executor needs, with no other type's state behind it; a callback's contract, `fn(&mut T)` or
  `Box<dyn FnMut(&mut T)>`, which says what a closure receives, not what the type holds; `#[cfg(test)]` items and
  `tests/`, where a stand-in shaped that way is what a fake is for.
- **R022's amendment stands.** The constructor that stores the borrow is still not reported there, because the field
  that stores it is reported here: the stored borrow is named once, where it lives.

| offence | correction |
|---|---|
| `` `Router::protocol` holds a `&mut` borrow, so state another type owns is changed through this one `` | let one type own that state; hold a shared borrow or a value, and return the change for the owner to apply |

The correction is R022's own, moved from the parameter to the field: the state has one owner, which alone changes it;
the others read it through a shared borrow or are handed values, and return what they decide for the owner to apply.

## Consequences

- **Adoption takes a baseline** where the exception is relied on today: the 46 and the 8 above. A repository then
  fails on a stored borrow added, and burns the recorded ones down as its contexts are taken apart.
- **Newly caught, beyond the contexts:** a type a foreign trait shapes to borrow -- an embedded network device's
  transmit token holding `&'a mut` the device's buffer, seen on a stale checkout and gone from its pushed main -- and a
  parser cursor holding `&'a mut &[u8]`, in an archived repository. Each is reported; whether a type implementing
  another crate's trait is left alone, as R022 leaves a trait impl's signature, is open until one is met on a pushed
  tree.

## Does not catch

Interior mutability -- `&'a RefCell<T>`, `&'a Cell<T>`, `&'a Mutex<T>`, `Rc<RefCell<T>>` -- which shares changeable
state through a shared reference the walk never sees; raw `*mut T` pointers; a borrow reaching a field through a type
parameter, `struct Holder<T> { held: T }` instantiated with `&mut Parts`; a `&mut` inside an `impl Trait` or `dyn`
bound; unions; and anything a macro generates.

## Related

- [R022-ADR-ReturnedMutationsRule](R022-ADR-ReturnedMutationsRule.md) -- the parameter that brings a borrow in; its
  amendment of 2026-10-25 is why the borrow is judged here.
- [R028-ADR-ImmutableReturnsRule](R028-ADR-ImmutableReturnsRule.md) -- the return that lends one out; the same walk
  and the same `&'static mut` exemption.
- [R035-ADR-RecordsAndObjectsRule](R035-ADR-RecordsAndObjectsRule.md) -- why such a type has a constructor at all.
