//! The challenge catalogue, embedded at build time from `challenges/`.
//!
//! Each challenge directory contains:
//!
//! - `challenge.toml`  metadata and grading checks (see CONTRIBUTING.md)
//! - `README.md`       the lesson and the task
//! - `hints.md`        progressive hints, separated by lines containing `---`
//! - `starter/`        files copied into the learner's workspace
//! - `solution/`       the reference solution
//! - `fixtures/`       optional hidden files used during grading

use serde::Deserialize;

include!(concat!(env!("OUT_DIR"), "/challenges_gen.rs"));

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Meta {
    pub title: String,
    pub part: String,
    /// The TLA+ module the learner writes, e.g. "Hello" for Hello.tla.
    pub module: String,
    /// Files the learner edits. Defaults to `<module>.tla`.
    #[serde(default)]
    pub files: Vec<String>,
    /// Config for the expression checks. Only needed when the learner's
    /// module declares CONSTANTS or VARIABLES: TLC only evaluates ASSUMEs
    /// once every constant has a value and, if there are variables, it has
    /// an INIT and NEXT to check. Defaults to an empty config.
    pub expr_cfg: Option<String>,
    #[serde(default)]
    pub expr: Vec<ExprCheck>,
    #[serde(default)]
    pub model: Vec<ModelCheck>,
}

/// Evaluates a constant expression against the learner's module.
/// Either `expr` + `equals`, or `holds` (a boolean that must be TRUE).
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ExprCheck {
    pub expr: Option<String>,
    pub equals: Option<String>,
    pub holds: Option<String>,
    /// Shown when the check fails.
    pub message: Option<String>,
}

/// Runs TLC on a spec and compares the outcome.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ModelCheck {
    pub name: String,
    /// Module to model-check; defaults to the learner's module. May be a fixture.
    pub spec: Option<String>,
    /// Contents of the TLC config file.
    pub cfg: String,
    /// "ok", "invariant:<Name>", "action:<Name>", "deadlock", "temporal",
    /// "assert", or "violation" (any of them).
    pub expect: String,
    /// Exact number of distinct states TLC must find (only with expect = "ok").
    pub states: Option<u64>,
    #[serde(default = "yes")]
    pub check_deadlock: bool,
    #[serde(default = "default_timeout")]
    pub timeout_secs: u64,
    pub message: Option<String>,
}

fn yes() -> bool {
    true
}
fn default_timeout() -> u64 {
    120
}

pub struct Challenge {
    pub id: &'static str,
    /// 1-based position in the course.
    pub number: usize,
    pub meta: Meta,
    files: &'static [(&'static str, &'static str)],
}

impl Challenge {
    pub fn file(&self, path: &str) -> Option<&'static str> {
        self.files.iter().find(|(p, _)| *p == path).map(|(_, c)| *c)
    }

    fn under(&self, prefix: &str) -> Vec<(&'static str, &'static str)> {
        self.files
            .iter()
            .filter_map(|(p, c)| p.strip_prefix(prefix).map(|rest| (rest, *c)))
            .collect()
    }

    pub fn readme(&self) -> &'static str {
        self.file("README.md").unwrap_or("(this challenge has no README)")
    }

    pub fn hints(&self) -> Vec<String> {
        let raw = self.file("hints.md").unwrap_or("");
        raw.split("\n---")
            .map(|h| h.trim().trim_start_matches('-').trim().to_string())
            .filter(|h| !h.is_empty())
            .collect()
    }

    pub fn starter_files(&self) -> Vec<(&'static str, &'static str)> {
        self.under("starter/")
    }
    pub fn solution_files(&self) -> Vec<(&'static str, &'static str)> {
        self.under("solution/")
    }
    pub fn fixture_files(&self) -> Vec<(&'static str, &'static str)> {
        self.under("fixtures/")
    }

    pub fn learner_files(&self) -> Vec<String> {
        if self.meta.files.is_empty() {
            vec![format!("{}.tla", self.meta.module)]
        } else {
            self.meta.files.clone()
        }
    }

    pub fn label(&self) -> String {
        format!("{:02}", self.number)
    }
}

fn validate(id: &str, m: &Meta) -> Result<(), String> {
    for (i, e) in m.expr.iter().enumerate() {
        let ok = matches!((&e.expr, &e.equals, &e.holds), (Some(_), Some(_), None) | (None, None, Some(_)));
        if !ok {
            return Err(format!(
                "{}: [[expr]] #{} needs either `expr` + `equals`, or `holds`",
                id,
                i + 1
            ));
        }
    }
    for c in &m.model {
        let e = c.expect.as_str();
        let ok = matches!(e, "ok" | "deadlock" | "temporal" | "assert" | "violation")
            || e.starts_with("invariant:")
            || e.starts_with("action:");
        if !ok {
            return Err(format!("{}: model check `{}` has unknown expect = {:?}", id, c.name, e));
        }
    }
    Ok(())
}

/// Loads every embedded challenge. Panics on malformed metadata, which
/// `cargo test` catches before release.
pub fn all() -> Vec<Challenge> {
    EMBEDDED
        .iter()
        .enumerate()
        .map(|(i, (id, files))| {
            let toml_src = files
                .iter()
                .find(|(p, _)| *p == "challenge.toml")
                .map(|(_, c)| *c)
                .unwrap_or_else(|| panic!("{} has no challenge.toml", id));
            let meta: Meta =
                toml::from_str(toml_src).unwrap_or_else(|e| panic!("{}/challenge.toml: {}", id, e));
            if let Err(e) = validate(id, &meta) {
                panic!("{}", e);
            }
            Challenge {
                id,
                number: i + 1,
                meta,
                files,
            }
        })
        .collect()
}

/// Finds a challenge by number ("3", "03") or by (a prefix of) its id.
pub fn find<'a>(all: &'a [Challenge], key: &str) -> Option<&'a Challenge> {
    if let Ok(n) = key.parse::<usize>() {
        return all.iter().find(|c| c.number == n);
    }
    let key = key.to_lowercase();
    all.iter()
        .find(|c| c.id == key)
        .or_else(|| all.iter().find(|c| c.id.contains(&key)))
}

#[cfg(test)]
mod tests {
    #[test]
    fn all_challenges_load() {
        let all = super::all();
        assert!(!all.is_empty());
        for c in &all {
            assert!(!c.starter_files().is_empty(), "{} has no starter files", c.id);
            assert!(!c.solution_files().is_empty(), "{} has no solution", c.id);
            assert!(c.hints().len() >= 2, "{} should have at least 2 hints", c.id);
            for f in c.learner_files() {
                assert!(
                    c.file(&format!("starter/{}", f)).is_some(),
                    "{}: learner file {} missing from starter/",
                    c.id,
                    f
                );
                assert!(
                    c.file(&format!("solution/{}", f)).is_some(),
                    "{}: learner file {} missing from solution/",
                    c.id,
                    f
                );
            }
        }
    }
}
