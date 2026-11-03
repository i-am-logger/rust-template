//! `cargo xtask arch`: what each role must be.
//!
//! * every member has a role, and every role-holder is a member;
//! * every crate but a quarantine crate inherits the workspace lints, which
//!   `forbid` unsafe code; a quarantine crate states them itself, the same
//!   lints at the same levels but `unsafe_code`, since Cargo cannot inherit
//!   them and change one (pillar 6);
//! * domain and core are `#![no_std]`, keep `alloc`/`std` out of `default`,
//!   and carry a crate-local `clippy.toml` with every workspace ban plus the
//!   sans-IO ones (pillars 2, 4, 5);
//! * the workspace has a domain crate and a core crate;
//! * domain and core hold no `extern crate std`, under any `cfg`: `alloc` may
//!   be opt-in, std never, so no feature brings I/O in (pillars 2, 5);
//! * core takes no callback in its public API, exposes `Event` and `Effect`,
//!   takes events through a public `&mut self` method with an `Event`
//!   parameter, and gives its effects through a public method of `&self` or
//!   `&mut self` that returns them, so the host polls and the core never pushes
//!   (pillar 2);
//! * every type in domain or core that derives `IntoBytes` is a record whose
//!   bytes cross a boundary (a file, a mapping, a socket), and its layout is a
//!   contract (pillar 4): `repr(C)` or `repr(transparent)`; `FromBytes`,
//!   `Immutable` and `KnownLayout` too, so any bytes of its size are a value
//!   and an enum is held as a byte read through a checked accessor; its size
//!   pinned by `const _: () = assert!(size_of::<T>() == N)`; private fields;
//!   each field a byte, a byte array, a little-endian zerocopy type with its
//!   byte order written in the type, or another record; and, if `repr(C)`,
//!   `kind` and `version` first, so stored bytes say what they are;
//! * the structural rules -- a domain and a core crate, the core's vocabulary,
//!   way in, way out, and property -- may be held by an entry in
//!   `exemptions.toml` while a workspace adopts the pillars (see `exempt.rs`);
//!   an unlisted failure fails, and so does an entry nothing fails;
//! * core has a `chunk_invariance_*` property: a test in a `proptest!` block
//!   whose inputs include at least two generated ones, the input and how it
//!   is split. A name check cannot tell a property from one fixed split; this
//!   asks for the shape of one. The mutants-diff check is the second line
//!   against a property that tests nothing: a mutant on a changed line that
//!   no test kills fails it.

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use anyhow::{Context, Result};

use crate::exempt::Exemptions;
use crate::report::Report;
use crate::scan::{self, Kind};
use crate::shape::{self, Found, Repr, Visible, Wire};
use crate::workspace::{Role, Workspace, files_under};

const GATE: &str = "arch";

/// Paths every domain and core `clippy.toml` must ban, beyond the workspace's.
const SANS_IO_BANS: &[&str] = &["std::time::Instant", "std::time::SystemTime"];

pub(crate) fn run(ws: &Workspace, r: &mut Report) -> Result<()> {
    control()?;
    roles(ws, r);
    let mut ex = Exemptions::load(&ws.root)?;
    for m in &ws.members {
        let Some(role) = ws.role(&m.name) else {
            continue;
        };
        lints(ws, r, &m.name, &m.manifest_path, role)?;
        if role.is_pure() {
            pure(ws, r, &m.name, m.dir(), &m.features)?;
        }
        if role == Role::Core {
            core(ws, r, &mut ex, &m.name, m.dir())?;
        }
    }
    records(ws, r)?;
    for (role, rule, what) in [
        (Role::Domain, "no-domain", "the types every pillar holds"),
        (Role::Core, "no-core", "the event-driven machine"),
    ] {
        if !ws.members.iter().any(|m| ws.role(&m.name) == Some(role)) {
            ex.fail(
                r,
                GATE,
                rule,
                "layers.toml",
                format!(
                    "no crate has role {}: the workspace has no home for {what} (pillars 1, 2, 5)",
                    role.name()
                ),
            );
        }
    }
    let held = ex.held();
    ex.finish(r, GATE);
    r.checked(
        GATE,
        format!(
            "{} crates against their roles{}",
            ws.members.len(),
            if held == 0 {
                String::new()
            } else {
                format!(", {held} structural failure(s) held by exemptions.toml")
            }
        ),
    );
    Ok(())
}

/// The positive control: the detectors this gate relies on must fire on
/// inputs known to be wrong.
fn control() -> Result<()> {
    scan::control()?;
    anyhow::ensure!(
        !has_no_std("fn main() {}"),
        "positive control failed: no_std detector fires on a file without it"
    );
    anyhow::ensure!(
        has_no_std("#![no_std]\n"),
        "positive control failed: no_std detector misses #![no_std]"
    );
    Ok(())
}

fn roles(ws: &Workspace, r: &mut Report) {
    for m in &ws.members {
        if ws.role(&m.name).is_none() {
            r.fail(
                GATE,
                &m.name,
                "has no role: add it to [crates] in layers.toml",
            );
        }
    }
    for name in ws.layers.crates.keys() {
        if !ws.is_member(name) {
            r.fail(
                GATE,
                "layers.toml",
                format!("names `{name}`, which is not a workspace member"),
            );
        }
    }
}

fn lints(ws: &Workspace, r: &mut Report, name: &str, manifest: &Path, role: Role) -> Result<()> {
    let text =
        fs::read_to_string(manifest).with_context(|| format!("reading {}", manifest.display()))?;
    let doc: toml::Table = toml::from_str(&text)?;
    let inherits = doc
        .get("lints")
        .and_then(|l| l.get("workspace"))
        .and_then(toml::Value::as_bool)
        == Some(true);
    if !inherits && role != Role::Quarantine {
        r.fail(GATE, ws.rel(manifest).to_string(), format!(
            "{name} must set `[lints] workspace = true`: only a quarantine crate may differ from the workspace lints (pillar 6)"
        ));
    }
    if role == Role::Quarantine {
        let root: toml::Table = toml::from_str(&fs::read_to_string(ws.root.join("Cargo.toml"))?)?;
        let want = root.get("workspace").and_then(|w| w.get("lints"));
        for diff in quarantine_lints(want, doc.get("lints")) {
            r.fail(
                GATE,
                ws.rel(manifest).to_string(),
                format!("{name}, a quarantine crate, {diff}: it keeps every workspace lint but `unsafe_code` (pillar 6)"),
            );
        }
    }
    Ok(())
}

/// How a quarantine crate's `[lints]` differ from the workspace's, ignoring
/// `rust.unsafe_code`, as one sentence each.
fn quarantine_lints(want: Option<&toml::Value>, have: Option<&toml::Value>) -> Vec<String> {
    let mut out = Vec::new();
    let table = |v: Option<&toml::Value>, group: &str| -> toml::Table {
        let mut t = v
            .and_then(|l| l.get(group))
            .and_then(toml::Value::as_table)
            .cloned()
            .unwrap_or_default();
        if group == "rust" {
            t.remove("unsafe_code");
        }
        t
    };
    for group in ["rust", "clippy"] {
        let (w, h) = (table(want, group), table(have, group));
        for (lint, level) in &w {
            match h.get(lint) {
                None => out.push(format!("drops `{group}::{lint}`")),
                Some(l) if l != level => out.push(format!(
                    "sets `{group}::{lint}` to {l} where the workspace sets {level}"
                )),
                Some(_) => {}
            }
        }
        for lint in h.keys().filter(|k| !w.contains_key(*k)) {
            out.push(format!(
                "adds `{group}::{lint}`, which the workspace does not set"
            ));
        }
    }
    out
}

fn has_no_std(src: &str) -> bool {
    syn::parse_file(src).is_ok_and(|f| f.attrs.iter().any(|a| a.path().is_ident("no_std")))
}

fn pure(
    ws: &Workspace,
    r: &mut Report,
    name: &str,
    dir: &Path,
    features: &std::collections::BTreeMap<String, Vec<String>>,
) -> Result<()> {
    let lib = dir.join("src/lib.rs");
    let src = fs::read_to_string(&lib).with_context(|| format!("reading {}", lib.display()))?;
    if !has_no_std(&src) {
        r.fail(
            GATE,
            ws.rel(&lib).to_string(),
            "must be `#![no_std]` (pillar 5)",
        );
    }
    for f in features.get("default").into_iter().flatten() {
        if f.contains("alloc") || f.contains("std") {
            r.fail(
                GATE,
                name,
                format!("`default` turns on `{f}`: alloc/std must be opt-in (pillar 5)"),
            );
        }
    }
    for file in files_under(&dir.join("src"), &["rs"])? {
        let src = fs::read_to_string(&file)?;
        for line in
            shape::extern_std(&src).with_context(|| format!("parsing {}", file.display()))?
        {
            r.fail(
                GATE,
                format!("{}:{line}", ws.rel(&file)),
                "`extern crate std` in a pure crate brings std's I/O back: `alloc` may be opt-in, std never (pillars 2, 5)",
            );
        }
    }
    clippy_bans(ws, r, dir)
}

/// The crate-local clippy.toml replaces the workspace one, so it must keep
/// every workspace ban and add the sans-IO ones.
fn clippy_bans(ws: &Workspace, r: &mut Report, dir: &Path) -> Result<()> {
    let local = dir.join("clippy.toml");
    let Ok(text) = fs::read_to_string(&local) else {
        r.fail(
            GATE,
            ws.rel(&local).to_string(),
            "missing: domain and core need their own clippy.toml (pillar 2)",
        );
        return Ok(());
    };
    let root = fs::read_to_string(ws.root.join("clippy.toml")).context("reading clippy.toml")?;
    let want = banned_paths(&root)?
        .into_iter()
        .chain(SANS_IO_BANS.iter().map(|s| (*s).to_string()));
    let have = banned_paths(&text)?;
    for path in want {
        if !have.contains(&path) {
            r.fail(
                GATE,
                ws.rel(&local).to_string(),
                format!("does not ban `{path}`"),
            );
        }
    }
    Ok(())
}

fn banned_paths(clippy_toml: &str) -> Result<Vec<String>> {
    let doc: toml::Table = toml::from_str(clippy_toml).context("parsing clippy.toml")?;
    let mut out = Vec::new();
    for key in ["disallowed-methods", "disallowed-types"] {
        for entry in doc
            .get(key)
            .and_then(toml::Value::as_array)
            .into_iter()
            .flatten()
        {
            if let Some(p) = entry.get("path").and_then(toml::Value::as_str) {
                out.push(p.to_string());
            }
        }
    }
    Ok(out)
}

fn core(ws: &Workspace, r: &mut Report, ex: &mut Exemptions, name: &str, dir: &Path) -> Result<()> {
    for file in files_under(&dir.join("src"), &["rs"])? {
        let src = fs::read_to_string(&file)?;
        let hits = scan::scan(&src, &[]).with_context(|| format!("parsing {}", file.display()))?;
        for h in hits.iter().filter(|h| h.kind == Kind::CallbackParam) {
            r.fail(
                GATE,
                format!("{}:{}", ws.rel(&file), h.line),
                format!(
                    "{}: a core's effects are queued and polled, never called back (pillar 2)",
                    h.what
                ),
            );
        }
    }
    shape_of_core(ws, r, ex, name, dir)?;
    let mut inputs = 0;
    for f in files_under(&dir.join("tests"), &["rs"]).unwrap_or_default() {
        let src = fs::read_to_string(&f)?;
        inputs = inputs.max(
            shape::invariance_inputs(&src).with_context(|| format!("parsing {}", f.display()))?,
        );
    }
    if inputs < 2 {
        ex.fail(r, GATE, "invariance-property", name, "needs a `chunk_invariance_*` property in tests/: a test in a `proptest!` block generating both the input and how it is split, whose effects must not depend on the split (pillar 2)");
    }
    Ok(())
}

/// Pillar 4 at the boundary: every record in domain and core, against the
/// rules in the module doc.
fn records(ws: &Workspace, r: &mut Report) -> Result<()> {
    let mut found = Vec::new();
    let mut sized = std::collections::BTreeSet::new();
    for m in &ws.members {
        if !ws.role(&m.name).is_some_and(Role::is_pure) {
            continue;
        }
        for file in files_under(&m.dir().join("src"), &["rs"])? {
            let src = fs::read_to_string(&file)?;
            let ctx = || format!("parsing {}", file.display());
            sized.extend(shape::sized(&src).with_context(ctx)?);
            for rec in shape::records(&src).with_context(ctx)? {
                found.push((file.clone(), rec));
            }
        }
    }
    let names: std::collections::BTreeSet<&str> =
        found.iter().map(|(_, rec)| rec.name.as_str()).collect();
    for (file, rec) in &found {
        let at = format!("{}:{}", ws.rel(file), rec.line);
        let mut fail = |what: String| {
            r.fail(
                GATE,
                at.clone(),
                format!("record `{}` {what} (pillar 4)", rec.name),
            )
        };
        if rec.repr == Repr::Other {
            fail("is neither `repr(C)` nor `repr(transparent)`: its layout is not stated".into());
        }
        for d in ["FromBytes", "Immutable", "KnownLayout"] {
            if !rec.derives.contains(d) {
                fail(format!(
                    "does not derive `{d}`: any bytes of its size must be a value, so an enum is held as a byte read through a checked accessor"
                ));
            }
        }
        if !sized.contains(&rec.name) {
            fail(
                "has no size assert: `const _: () = assert!(size_of::<T>() == N)` pins its layout"
                    .into(),
            );
        }
        for f in &rec.fields {
            let field = if f.name.is_empty() {
                "tuple field".to_string()
            } else {
                format!("field `{}`", f.name)
            };
            if f.public == Visible::Public {
                fail(format!(
                    "has a public {field}: a record's bytes are read through typed accessors"
                ));
            }
            match shape::wire(&f.ty) {
                Wire::Native => fail(format!(
                    "has a native-endian {field}: stored bytes are little-endian, with the byte order written in the type (`little_endian::U64`)"
                )),
                Wire::Named if !names.contains(last_name(&f.ty).as_str()) => fail(format!(
                    "has a {field} of a type that is neither bytes, little-endian nor a record"
                )),
                Wire::Bytes | Wire::LittleEndian | Wire::Named => {}
            }
        }
        if rec.repr == Repr::C {
            let first: Vec<&str> = rec.fields.iter().take(2).map(|f| f.name.as_str()).collect();
            if first != ["kind", "version"] {
                fail(
                    "does not start with `kind` and `version`: stored bytes must say what they are"
                        .into(),
                );
            }
        }
    }
    Ok(())
}

fn last_name(ty: &syn::Type) -> String {
    match ty {
        syn::Type::Path(p) => p
            .path
            .segments
            .last()
            .map(|s| s.ident.to_string())
            .unwrap_or_default(),
        _ => String::new(),
    }
}

/// Events in through a `&mut self` method, effects out through a method the
/// host calls, both on types the crate root exposes as `Event` and `Effect`.
fn shape_of_core(
    ws: &Workspace,
    r: &mut Report,
    ex: &mut Exemptions,
    name: &str,
    dir: &Path,
) -> Result<()> {
    let lib = dir.join("src/lib.rs");
    let exposed = shape::exposed(&fs::read_to_string(&lib)?)
        .with_context(|| format!("parsing {}", lib.display()))?;
    for word in ["Event", "Effect"] {
        if !exposed.contains(word) {
            ex.fail(
                r,
                GATE,
                "core-vocabulary",
                ws.rel(&lib).to_string(),
                format!("{name} does not expose `{word}` at its root: a core's whole vocabulary is events in and effects out (pillar 2)"),
            );
        }
    }
    let mut by_type: BTreeMap<String, shape::Ways> = BTreeMap::new();
    for file in files_under(&dir.join("src"), &["rs"])? {
        let found = shape::ways(&fs::read_to_string(&file)?)
            .with_context(|| format!("parsing {}", file.display()))?;
        for (ty, w) in found {
            let entry = by_type.entry(ty).or_default();
            *entry = entry.merge(w);
        }
    }
    let entry = by_type.values().any(|w| w.entry == Found::Present);
    let machine = by_type
        .values()
        .any(|w| w.entry == Found::Present && w.poll == Found::Present);
    if !entry {
        ex.fail(r, GATE, "core-entry", name, "has no public `&mut self` method taking an `Event`: input reaches a core only as events (pillar 2)");
    } else if !machine {
        ex.fail(r, GATE, "core-poll", name, "has no public method of `&self` or `&mut self` returning its `Effect`s on the type that takes the events: the host polls what the core owes, and the core never pushes (pillar 2)");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lints(text: &str) -> toml::Value {
        toml::from_str::<toml::Table>(text).unwrap().into()
    }

    #[test]
    fn a_quarantine_crate_keeps_every_lint_but_unsafe_code() {
        let workspace = lints(
            "[rust]\nunsafe_code = \"forbid\"\nunused = \"deny\"\n[clippy]\nundocumented_unsafe_blocks = \"deny\"\n",
        );
        let same = lints(
            "[rust]\nunsafe_code = \"allow\"\nunused = \"deny\"\n[clippy]\nundocumented_unsafe_blocks = \"deny\"\n",
        );
        assert!(quarantine_lints(Some(&workspace), Some(&same)).is_empty());
        let drifted = lints("[rust]\nunused = \"warn\"\nextra = \"allow\"\n[clippy]\n");
        let found = quarantine_lints(Some(&workspace), Some(&drifted));
        assert_eq!(
            found.len(),
            3,
            "unused lowered, extra added, the clippy lint dropped: {found:?}"
        );
        assert_eq!(quarantine_lints(Some(&workspace), None).len(), 2);
    }
}
