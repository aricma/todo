//! The rule flags: validate ids and turn them into the disabled set the library takes.

use std::collections::BTreeSet;

use aricma_todo_lib::format::rule;

#[derive(Clone, Debug, Default)]
pub struct Choice {
    pub warn: BTreeSet<&'static str>,
    pub disabled: BTreeSet<&'static str>,
}

impl Choice {
    pub fn parse(warn: &[String], disable: &[String]) -> Result<Self, String> {
        let mut choice = Self::default();
        for raw in warn {
            choice.warn.insert(lookup(raw)?);
        }
        for raw in disable {
            choice.disabled.insert(lookup(raw)?);
        }
        Ok(choice)
    }

    pub fn disabled(&self) -> Vec<&'static str> {
        self.disabled.iter().copied().collect()
    }
}

fn lookup(raw: &str) -> Result<&'static str, String> {
    let id = raw.trim();
    rule(id)
        .map(|rule| rule.id)
        .ok_or_else(|| format!("unknown rule: {id}"))
}
