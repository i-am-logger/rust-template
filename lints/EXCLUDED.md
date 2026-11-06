# The strict set: what is left out, and what no plant can show

`Cargo.toml`'s `[workspace.lints]` denies every clippy group, the restriction
lints and what rustc and rustdoc leave off, by name (`docs/decisions.md` D1).
Each lint it names has a plant in `lints/plants/<tool>/<lint>.rs`, a fault that
lint must catch, and the `lint-plants` check fails when one does not fire, or is
denied with no plant possible, below. A group's plant shows one of its members.
What is left out is here, each with its reason.

## No fault class

- `clippy::arbitrary_source_item_ordering`: alphabetical items scatter what reads together, and churn every diff
- `clippy::big_endian_bytes`, `host_endian_bytes`, `little_endian_bytes`: together they ban all; a format declares the one it uses
- `clippy::blanket_clippy_restriction_lints`: only about enabling the whole group, which this set does not do
- `clippy::exhaustive_enums`, `exhaustive_structs`: demand non_exhaustive, which defeats closed-set matching and contradicts wildcard_enum_match_arm
- `clippy::implicit_return`: contradicts needless_return, in clippy::all
- `clippy::integer_division_remainder_used`: on a signed value modulo_arithmetic already fires, and on an unsigned one `%` has no fault
- `clippy::missing_inline_in_public_items`: forces `#[inline]` on every public item, at a cost in build time
- `clippy::missing_trait_methods`: asks every impl to write out provided methods, which defeats them
- `clippy::mod_module_files`, `self_named_module_files`: a contradictory pair
- `clippy::multiple_inherent_impl`: bans grouping an `impl` by concern; a clash is the compiler's error
- `clippy::pattern_type_mismatch`: contradicts ref_patterns and match ergonomics together
- `clippy::print_stdout`, `print_stderr`: a program prints
- `clippy::pub_use`: bans the re-export facade the layers rely on
- `clippy::pub_with_shorthand`: contradicts pub_without_shorthand; `pub(crate)` is the idiom
- `clippy::question_mark_used`: bans `?`
- `clippy::redundant_pub_crate`: contradicts rustc's unreachable_pub
- `clippy::semicolon_outside_block`: with semicolon_inside_block denied too, a block statement fails one of the pair whichever side its semicolon is on, and clippy says of each "Either way is fine"; `{ stmt; }` is the form kept
- `clippy::separated_literal_suffix`: contradicts unseparated_literal_suffix
- `clippy::shadow_same`: `let x = x;` moves a value into a closure; with no move, redundant_locals fires
- `clippy::single_call_fn`: contradicts too_many_lines and sans-IO seams: forbids naming a step used once
- `clippy::single_char_lifetime_names`: `'a` is the Rust book's own form, and a wrong lifetime is the compiler's error
- `clippy::tests_outside_test_module`: a file under `tests/` holds its tests at its root
- `dead_code_pub_in_binary`: treats a library's test build as a binary and reports its public items unused
- `unnameable_types`: a sealed trait is a public item with a private name
- `unused_crate_dependencies`: false positives across a package's targets, by its own docs

## Denied, no plant possible on edition 2024 stable

These stay denied: each costs nothing, and catches its fault if an edition, a
toolchain or a dependency brings that fault back. No plant can show one today,
since the workspace is edition 2024 on stable rustc. The `lint-plants` check reads
this list, one lint a line: each must still be denied in the table, and each lint
the table denies with no plant must be here.

- `rust::deprecated_safe_2024`: edition 2024 refuses the code itself, as an error
- `rust::missing_unsafe_on_extern`: edition 2024 refuses the code itself, as an error
- `rust::rust_2021_incompatible_or_patterns`: edition 2024 refuses the code itself, as an error
- `rust::rust_2024_incompatible_pat`: edition 2024 refuses the code itself, as an error
- `rust::unsafe_attr_outside_unsafe`: edition 2024 refuses the code itself, as an error
- `rust::absolute_paths_not_starting_with_crate`: migrates code of the 2015 edition
- `rust::keyword_idents_2018`: migrates code of the 2015 edition
- `rust::rust_2021_incompatible_closure_captures`: migrates code of the 2018 edition
- `rust::rust_2021_prefixes_incompatible_syntax`: migrates code of the 2018 edition
- `rust::rust_2021_prelude_collisions`: migrates code of the 2018 edition
- `rust::edition_2024_expr_fragment_specifier`: migrates code of the 2021 edition
- `rust::if_let_rescope`: migrates code of the 2021 edition
- `rust::impl_trait_overcaptures`: migrates code of the 2021 edition
- `rust::keyword_idents_2024`: migrates code of the 2021 edition
- `rust::rust_2024_guarded_string_incompatible_syntax`: migrates code of the 2021 edition
- `rust::rust_2024_prelude_collisions`: migrates code of the 2021 edition
- `rust::tail_expr_drop_order`: migrates code of the 2021 edition
- `rust::unstable_features`: stable rustc refuses `#![feature]` itself (E0554), and `rust-toolchain.toml` pins a stable release
- `rust::linker_info`: "forwards warnings from the linker that are known to be informational-only" [[source: rustc-lint-listing §linker-info]], which say nothing about the source
- `rust::deprecated_in_future`: not among the lints the rustc book lists as allowed by default [[source: rustc-lint-listing §index]], and a crate's own `#[deprecated(since = "99.0.0")]` does not trigger it

## Held by other means

`clippy::float_arithmetic` is denied at the root of each pure crate and free in a
program. `non_ascii_idents` is denied, with one `#![expect]` at the domain crate's
root: zerocopy's derive expands to a name that isn't ASCII, and rustc takes this
lint only at a crate's root, so a real non-ASCII name in that crate goes uncaught.
`clippy::multiple_crate_versions` holds, with `allowed-duplicate-crates = ["syn"]`:
`syn` 2 through zerocopy-derive, `syn` 3 through clap_derive and thiserror-impl.
