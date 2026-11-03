//! `exemptions.toml`: the structural rules of `arch` a workspace does not meet
//! yet, each listed with why and what ends it.
//!
//! A count can be frozen and ratcheted down (`budgets.toml`); a missing core
//! crate cannot, and an empty crate kept to satisfy a gate checks nothing. So
//! an adopting workspace lists the structural failure instead, the way an
//! `#[expect]` lists a lint: a listed failure is held, an unlisted one fails,
//! and an entry whose failure no longer happens fails too, so it is deleted
//! the moment the work it waits for lands. Entries are only ever deleted;
//! `cargo xtask init --ratchet` writes the first ones.

use std::fs;
use std::path::Path;

use anyhow::{Context, Result, bail};
use serde::Deserialize;

use crate::report::Report;

/// The rules an entry may name, with what each is.
pub(crate) const RULES: &[(&str, &str)] = &[
    ("no-domain", "the workspace has no crate of role domain"),
    ("no-core", "the workspace has no crate of role core"),
    (
        "core-vocabulary",
        "the core does not expose `Event` and `Effect`",
    ),
    (
        "core-entry",
        "no core type takes `Event`s through `&mut self`",
    ),
    (
        "core-poll",
        "the core type that takes events does not lend its `Effect`s",
    ),
    (
        "invariance-property",
        "the core has no `chunk_invariance_*` property",
    ),
];

#[derive(Debug, Deserialize)]
struct File {
    #[serde(default)]
    exempt: Vec<Entry>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Entry {
    rule: String,
    place: String,
    reason: String,
    until: String,
}

/// The entries, and which of them a run has used.
#[derive(Debug, Default)]
pub(crate) struct Exemptions {
    entries: Vec<Entry>,
    used: Vec<Use>,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Use {
    Unused,
    Used,
}

impl Exemptions {
    /// `exemptions.toml` under `root`, or none where it does not exist.
    pub(crate) fn load(root: &Path) -> Result<Self> {
        let path = root.join("exemptions.toml");
        let Ok(text) = fs::read_to_string(&path) else {
            return Ok(Self::default());
        };
        Self::parse(&text).with_context(|| format!("reading {}", path.display()))
    }

    fn parse(text: &str) -> Result<Self> {
        let file: File = toml::from_str(text)?;
        for e in &file.exempt {
            if !RULES.iter().any(|(r, _)| *r == e.rule) {
                bail!(
                    "`{}` is not a rule an exemption may name; these are: {}",
                    e.rule,
                    RULES.iter().map(|(r, _)| *r).collect::<Vec<_>>().join(", ")
                );
            }
            if e.reason.trim().is_empty() || e.until.trim().is_empty() {
                bail!(
                    "the exemption for `{}` at `{}` needs a reason and an until",
                    e.rule,
                    e.place
                );
            }
        }
        let used = vec![Use::Unused; file.exempt.len()];
        Ok(Self {
            entries: file.exempt,
            used,
        })
    }

    /// Reports a structural failure, unless an entry holds it.
    pub(crate) fn fail(
        &mut self,
        r: &mut Report,
        gate: &'static str,
        rule: &str,
        place: impl Into<String>,
        message: impl Into<String>,
    ) {
        let place = place.into();
        match self
            .entries
            .iter()
            .position(|e| e.rule == rule && e.place == place)
        {
            Some(i) => self.used[i] = Use::Used,
            None => r.fail(gate, place, message),
        }
    }

    /// Fails every entry no failure used: what it waited for has landed.
    pub(crate) fn finish(self, r: &mut Report, gate: &'static str) {
        for (e, u) in self.entries.iter().zip(&self.used) {
            if *u == Use::Unused {
                r.fail(
                    gate,
                    "exemptions.toml",
                    format!(
                        "`{}` at `{}` no longer fires: delete the entry ({})",
                        e.rule, e.place, e.reason
                    ),
                );
            }
        }
    }

    /// How many failures entries held.
    pub(crate) fn held(&self) -> usize {
        self.used.iter().filter(|u| **u == Use::Used).count()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_entry_holds_its_failure_and_fails_once_unused() {
        let text = "[[exempt]]\nrule = \"no-core\"\nplace = \"layers.toml\"\nreason = \"no core yet\"\nuntil = \"the core slice\"\n";
        let mut r = Report::default();
        let mut ex = Exemptions::parse(text).unwrap();
        ex.fail(&mut r, "arch", "no-core", "layers.toml", "no core");
        ex.fail(&mut r, "arch", "no-domain", "layers.toml", "no domain");
        assert_eq!(ex.held(), 1);
        ex.finish(&mut r, "arch");
        assert_eq!(
            r.count(),
            1,
            "the unlisted failure fails; the used entry does not"
        );

        let mut r = Report::default();
        let ex = Exemptions::parse(text).unwrap();
        ex.finish(&mut r, "arch");
        assert_eq!(r.count(), 1, "an entry no failure used fails");
    }

    #[test]
    fn an_entry_must_name_a_known_rule_and_say_why() {
        assert!(
            Exemptions::parse(
                "[[exempt]]\nrule = \"budgets\"\nplace = \"x\"\nreason = \"r\"\nuntil = \"u\"\n"
            )
            .is_err()
        );
        assert!(
            Exemptions::parse(
                "[[exempt]]\nrule = \"no-core\"\nplace = \"x\"\nreason = \" \"\nuntil = \"u\"\n"
            )
            .is_err()
        );
    }
}
