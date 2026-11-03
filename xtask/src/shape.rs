//! What pillar 2 requires a core to look like, read from its source: the
//! names it exposes, the way events go in and effects come out, and the
//! chunk-invariance property. Pure functions over source text, so `arch`
//! decides and these only read.

use std::collections::{BTreeMap, BTreeSet};

use proc_macro2::{TokenStream, TokenTree};
use quote::ToTokens;
use syn::{FnArg, ImplItem, Item, ReturnType, Type, UseTree, Visibility};

/// The names a crate root makes public: its own `pub` items and what it
/// `pub use`s, by the name they are reached under.
pub(crate) fn exposed(lib: &str) -> syn::Result<BTreeSet<String>> {
    let file = syn::parse_file(lib)?;
    let mut out = BTreeSet::new();
    for item in &file.items {
        match item {
            Item::Enum(e) if public(&e.vis) => {
                out.insert(e.ident.to_string());
            }
            Item::Struct(s) if public(&s.vis) => {
                out.insert(s.ident.to_string());
            }
            Item::Type(t) if public(&t.vis) => {
                out.insert(t.ident.to_string());
            }
            Item::Use(u) if public(&u.vis) => leaves(&u.tree, &mut out),
            _ => {}
        }
    }
    Ok(out)
}

fn leaves(tree: &UseTree, out: &mut BTreeSet<String>) {
    match tree {
        UseTree::Path(p) => leaves(&p.tree, out),
        UseTree::Name(n) => {
            out.insert(n.ident.to_string());
        }
        UseTree::Rename(r) => {
            out.insert(r.rename.to_string());
        }
        UseTree::Group(g) => g.items.iter().for_each(|t| leaves(t, out)),
        UseTree::Glob(_) => {}
    }
}

fn public(vis: &Visibility) -> bool {
    matches!(vis, Visibility::Public(_))
}

/// How one type's public methods take events and give effects.
#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
pub(crate) struct Ways {
    /// A public `&mut self` method with a parameter of type `Event`.
    pub(crate) entry: Found,
    /// A public method of `&self` or `&mut self` whose return type names
    /// `Effect`: what the core owes, read where the core holds it.
    pub(crate) poll: Found,
}

/// Whether a way exists.
#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
pub(crate) enum Found {
    #[default]
    Absent,
    Present,
}

impl Found {
    fn or(self, other: Self) -> Self {
        if self == Self::Present || other == Self::Present {
            Self::Present
        } else {
            Self::Absent
        }
    }
}

impl Ways {
    pub(crate) fn merge(self, other: Self) -> Self {
        Self {
            entry: self.entry.or(other.entry),
            poll: self.poll.or(other.poll),
        }
    }
}

/// The ways each type offers in one source file, by the type's name, from its
/// inherent `impl` blocks at any depth of inline modules. The machine is the
/// type that has both: a queue type that only lends its effects is not one.
pub(crate) fn ways(src: &str) -> syn::Result<BTreeMap<String, Ways>> {
    let file = syn::parse_file(src)?;
    let mut out = BTreeMap::new();
    ways_in(&file.items, &mut out);
    Ok(out)
}

fn ways_in(items: &[Item], out: &mut BTreeMap<String, Ways>) {
    for item in items {
        match item {
            Item::Impl(imp) if imp.trait_.is_none() => {
                let Type::Path(self_ty) = &*imp.self_ty else {
                    continue;
                };
                let Some(ty) = self_ty.path.segments.last() else {
                    continue;
                };
                let mut found = Ways::default();
                for f in imp.items.iter().filter_map(|i| match i {
                    ImplItem::Fn(f) if public(&f.vis) => Some(f),
                    _ => None,
                }) {
                    let Some(receiver) = f.sig.receiver() else {
                        continue;
                    };
                    let borrows = receiver.reference.is_some();
                    let mutable = borrows && receiver.mutability.is_some();
                    let takes_event = f.sig.inputs.iter().any(|a| match a {
                        FnArg::Typed(t) => names(&t.ty.to_token_stream(), "Event"),
                        FnArg::Receiver(_) => false,
                    });
                    let gives_effects = match &f.sig.output {
                        ReturnType::Type(_, ty) => names(&ty.to_token_stream(), "Effect"),
                        ReturnType::Default => false,
                    };
                    if mutable && takes_event {
                        found.entry = Found::Present;
                    }
                    if borrows && gives_effects {
                        found.poll = Found::Present;
                    }
                }
                let entry = out.entry(ty.ident.to_string()).or_default();
                *entry = entry.merge(found);
            }
            Item::Mod(m) => {
                if let Some((_, inner)) = &m.content {
                    ways_in(inner, out);
                }
            }
            _ => {}
        }
    }
}

/// Whether `tokens` holds the identifier `name` itself, not a longer one.
fn names(tokens: &TokenStream, name: &str) -> bool {
    tokens.clone().into_iter().any(|t| match t {
        TokenTree::Ident(i) => i == name,
        TokenTree::Group(g) => names(&g.stream(), name),
        TokenTree::Punct(_) | TokenTree::Literal(_) => false,
    })
}

/// The lines of every `extern crate std` in a file, at any depth of inline
/// modules and under any `cfg`.
pub(crate) fn extern_std(src: &str) -> syn::Result<Vec<usize>> {
    let file = syn::parse_file(src)?;
    let mut out = Vec::new();
    extern_std_in(&file.items, &mut out);
    Ok(out)
}

fn extern_std_in(items: &[Item], out: &mut Vec<usize>) {
    for item in items {
        match item {
            Item::ExternCrate(e) if e.ident == "std" => {
                out.push(e.ident.span().start().line);
            }
            Item::Mod(m) => {
                if let Some((_, inner)) = &m.content {
                    extern_std_in(inner, out);
                }
            }
            _ => {}
        }
    }
}

/// The most generated inputs any `chunk_invariance_*` test in a file takes
/// inside a `proptest!` block: 0 where there is none, or only plain tests.
/// Comments are not tokens, so a name in a comment counts for nothing.
pub(crate) fn invariance_inputs(src: &str) -> syn::Result<usize> {
    let file = syn::parse_file(src)?;
    Ok(file
        .items
        .iter()
        .filter_map(|i| match i {
            Item::Macro(m)
                if m.mac
                    .path
                    .segments
                    .last()
                    .is_some_and(|s| s.ident == "proptest") =>
            {
                Some(generated_inputs(&m.mac.tokens))
            }
            _ => None,
        })
        .max()
        .unwrap_or(0))
}

fn generated_inputs(tokens: &TokenStream) -> usize {
    let toks: Vec<TokenTree> = tokens.clone().into_iter().collect();
    let mut most = 0;
    for w in toks.windows(3) {
        if let [
            TokenTree::Ident(f),
            TokenTree::Ident(name),
            TokenTree::Group(args),
        ] = w
            && f == "fn"
            && name.to_string().starts_with("chunk_invariance_")
        {
            let ins = args
                .stream()
                .into_iter()
                .filter(|t| matches!(t, TokenTree::Ident(i) if i == "in"))
                .count();
            most = most.max(ins);
        }
    }
    most
}

/// A type that derives `IntoBytes`: its bytes are meant to cross a boundary
/// (a file, a mapping, a socket), so its layout is a contract.
#[derive(Clone, PartialEq, Eq, Debug)]
pub(crate) struct Record {
    pub(crate) name: String,
    pub(crate) line: usize,
    /// `repr(C)`, `repr(transparent)`, or neither.
    pub(crate) repr: Repr,
    /// The zerocopy traits it derives, by name.
    pub(crate) derives: BTreeSet<String>,
    /// Its fields, in order: name (empty for a tuple field), whether public,
    /// and the type as tokens.
    pub(crate) fields: Vec<Field>,
}

/// How a record is laid out.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Repr {
    C,
    Transparent,
    Other,
}

/// One field of a record.
#[derive(Clone, PartialEq, Eq, Debug)]
pub(crate) struct Field {
    pub(crate) name: String,
    pub(crate) public: Visible,
    pub(crate) ty: Type,
}

/// Whether a field is part of the public API.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Visible {
    Public,
    Private,
}

/// Every record in a file, at any depth of inline modules.
pub(crate) fn records(src: &str) -> syn::Result<Vec<Record>> {
    let file = syn::parse_file(src)?;
    let mut out = Vec::new();
    records_in(&file.items, &mut out);
    Ok(out)
}

fn records_in(items: &[Item], out: &mut Vec<Record>) {
    for item in items {
        match item {
            Item::Struct(s) => {
                let mut derives = BTreeSet::new();
                let mut repr = Repr::Other;
                for a in &s.attrs {
                    let toks = a.meta.to_token_stream();
                    if a.path().is_ident("derive") {
                        for t in toks.into_iter() {
                            if let TokenTree::Group(g) = t {
                                for i in g.stream() {
                                    if let TokenTree::Ident(i) = i {
                                        derives.insert(i.to_string());
                                    }
                                }
                            }
                        }
                    } else if a.path().is_ident("repr") {
                        if names(&toks, "C") {
                            repr = Repr::C;
                        } else if names(&toks, "transparent") {
                            repr = Repr::Transparent;
                        }
                    }
                }
                if !derives.contains("IntoBytes") {
                    continue;
                }
                let fields = s
                    .fields
                    .iter()
                    .map(|f| Field {
                        name: f
                            .ident
                            .as_ref()
                            .map(ToString::to_string)
                            .unwrap_or_default(),
                        public: if public(&f.vis) {
                            Visible::Public
                        } else {
                            Visible::Private
                        },
                        ty: f.ty.clone(),
                    })
                    .collect();
                out.push(Record {
                    name: s.ident.to_string(),
                    line: s.ident.span().start().line,
                    repr,
                    derives,
                    fields,
                });
            }
            Item::Mod(m) => {
                if let Some((_, inner)) = &m.content {
                    records_in(inner, out);
                }
            }
            _ => {}
        }
    }
}

/// The types a file pins the size of: `const _: () = assert!(..size_of::<T>()..)`.
pub(crate) fn sized(src: &str) -> syn::Result<BTreeSet<String>> {
    let file = syn::parse_file(src)?;
    let mut out = BTreeSet::new();
    for item in &file.items {
        if let Item::Const(c) = item
            && c.ident == "_"
        {
            let toks: Vec<TokenTree> = flatten(&c.expr.to_token_stream());
            // `size_of`, `:`, `:`, `<`, then the type.
            for (i, t) in toks.iter().enumerate() {
                if matches!(t, TokenTree::Ident(s) if s == "size_of")
                    && let Some(TokenTree::Ident(ty)) = toks.get(i + 4)
                {
                    out.insert(ty.to_string());
                }
            }
        }
    }
    Ok(out)
}

fn flatten(tokens: &TokenStream) -> Vec<TokenTree> {
    let mut out = Vec::new();
    for t in tokens.clone() {
        match t {
            TokenTree::Group(g) => out.extend(flatten(&g.stream())),
            other => out.push(other),
        }
    }
    out
}

/// What a field's type is, for a record that crosses a boundary.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Wire {
    /// A byte, or an array of bytes: no byte order.
    Bytes,
    /// A zerocopy little-endian integer or float, its byte order written in
    /// the type (`little_endian::U64`, `U64<LittleEndian>`, `U64<LE>`).
    LittleEndian,
    /// A native integer, float, `bool` or `char` wider than a byte, or a
    /// zerocopy one whose byte order the type does not say: its bytes can
    /// differ between machines.
    Native,
    /// Any other type: acceptable only if it is a record itself.
    Named,
}

/// Classifies a field type.
pub(crate) fn wire(ty: &Type) -> Wire {
    match ty {
        Type::Array(a) => match wire(&a.elem) {
            Wire::Bytes => Wire::Bytes,
            other => other,
        },
        Type::Path(p) => {
            let Some(last) = p.path.segments.last() else {
                return Wire::Named;
            };
            let id = last.ident.to_string();
            if id == "u8" || id == "i8" {
                return Wire::Bytes;
            }
            if [
                "u16", "u32", "u64", "u128", "i16", "i32", "i64", "i128", "usize", "isize", "f32",
                "f64", "bool", "char",
            ]
            .contains(&id.as_str())
            {
                return Wire::Native;
            }
            let ordered = [
                "U16", "U32", "U64", "U128", "I16", "I32", "I64", "I128", "F32", "F64", "Usize",
                "Isize",
            ]
            .contains(&id.as_str());
            let path = p.to_token_stream();
            let little = ["little_endian", "LittleEndian", "LE"]
                .iter()
                .any(|w| names(&path, w));
            match (ordered, little) {
                (true, true) => Wire::LittleEndian,
                (true, false) => Wire::Native,
                (false, _) => Wire::Named,
            }
        }
        _ => Wire::Named,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exposed_names_cover_items_and_reexports() {
        let names = exposed(
            "pub enum Event {}\nstruct Hidden;\npub use a::{Effect, b::Wire as W};\npub use c::*;\n",
        )
        .unwrap();
        assert_eq!(
            names.into_iter().collect::<Vec<_>>(),
            ["Effect", "Event", "W"]
        );
    }

    #[test]
    fn ways_need_a_mutable_entry_and_a_borrowing_poll() {
        let good = "struct M;\nimpl M {\n pub fn handle(&mut self, e: Event<'_>) {}\n pub fn effects(&self) -> &[Effect] { &[] }\n}\n";
        let both = Ways {
            entry: Found::Present,
            poll: Found::Present,
        };
        assert_eq!(ways(good).unwrap().get("M"), Some(&both));
        let bad = "struct M;\nimpl M {\n pub fn handle(&self, e: Event) {}\n pub fn effects(self) -> Vec<Effect> { vec![] }\n fn private(&mut self, e: Event) {}\n}\nimpl T for M { fn f(&mut self, e: Event) {} }\n";
        assert_eq!(ways(bad).unwrap().get("M"), Some(&Ways::default()));
        let longer = "struct M;\nimpl M { pub fn f(&mut self, e: Events) -> &[Effects] { &[] } }\n";
        assert_eq!(ways(longer).unwrap().get("M"), Some(&Ways::default()));
        // The entry on one type and the effects lent by another: no machine.
        let split = "impl M { pub fn handle(&mut self, e: Event) {} }\nimpl Q { pub fn as_slice(&self) -> &[Effect] { &[] } }\n";
        let w = ways(split).unwrap();
        assert!(w.values().all(|w| *w != both), "{w:?}");
    }

    #[test]
    fn records_are_the_types_that_derive_into_bytes() {
        let src = "#[derive(Clone, zerocopy::IntoBytes, FromBytes)]\n#[repr(C)]\npub struct R { kind: u8, pub n: little_endian::U32 }\n#[derive(Clone)]\nstruct Plain(u64);\nconst _: () = assert!(core::mem::size_of::<R>() == 6);\n";
        let found = records(src).unwrap();
        assert_eq!(found.len(), 1);
        let r = &found[0];
        assert_eq!((r.name.as_str(), r.repr), ("R", Repr::C));
        assert!(r.derives.contains("IntoBytes") && r.derives.contains("FromBytes"));
        assert_eq!(
            r.fields
                .iter()
                .map(|f| (f.name.as_str(), f.public))
                .collect::<Vec<_>>(),
            [("kind", Visible::Private), ("n", Visible::Public)]
        );
        assert_eq!(sized(src).unwrap().into_iter().collect::<Vec<_>>(), ["R"]);
    }

    #[test]
    fn a_field_is_bytes_little_endian_native_or_named() {
        let ty = |s: &str| syn::parse_str::<Type>(s).unwrap();
        assert_eq!(wire(&ty("u8")), Wire::Bytes);
        assert_eq!(wire(&ty("[u8; 4]")), Wire::Bytes);
        assert_eq!(wire(&ty("little_endian::U64")), Wire::LittleEndian);
        assert_eq!(wire(&ty("U32<LittleEndian>")), Wire::LittleEndian);
        assert_eq!(
            wire(&ty("U32")),
            Wire::Native,
            "the byte order must be written"
        );
        assert_eq!(wire(&ty("big_endian::U32")), Wire::Native);
        assert_eq!(wire(&ty("u32")), Wire::Native);
        assert_eq!(wire(&ty("[u16; 2]")), Wire::Native);
        assert_eq!(wire(&ty("Other")), Wire::Named);
    }

    #[test]
    fn extern_std_is_found_under_any_cfg() {
        let src = "#![no_std]\n#[cfg(feature = \"x\")]\nextern crate std;\nmod m { extern crate std; }\nextern crate alloc;\n";
        assert_eq!(extern_std(src).unwrap(), [3, 4]);
    }

    #[test]
    fn invariance_counts_generated_inputs_inside_proptest_only() {
        let property = "proptest! {\n #[test]\n fn chunk_invariance_split(bytes in input(), cuts in cuts()) {}\n}\n";
        assert_eq!(invariance_inputs(property).unwrap(), 2);
        let plain = "// fn chunk_invariance_in_a_comment(x in y)\n#[test]\nfn chunk_invariance_plain() {}\n";
        assert_eq!(invariance_inputs(plain).unwrap(), 0);
    }
}
