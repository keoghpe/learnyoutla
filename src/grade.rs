//! Grading: copy the learner's files to a scratch directory, wrap them in
//! generated test modules, run TLC and compare what it reports.

use crate::challenges::{Challenge, ExprCheck, ModelCheck};
use crate::tlc::{self, Outcome, TlcRun, Tools, TraceStep};
use crate::util::{write_file, TempDir};
use std::fs;
use std::path::Path;
use std::time::Duration;

pub struct CheckResult {
    pub label: String,
    pub passed: bool,
    pub detail: Vec<String>,
}

pub enum Graded {
    /// Every check ran (some may have failed).
    Report(Vec<CheckResult>),
    /// Grading couldn't get going: missing file, parse error, …
    Fatal(String),
}

impl Graded {
    pub fn passed(&self) -> bool {
        match self {
            Graded::Report(r) => !r.is_empty() && r.iter().all(|c| c.passed),
            Graded::Fatal(_) => false,
        }
    }
}

const CHECK_MODULE: &str = "LYT_Checks";

pub fn grade(ch: &Challenge, learner_dir: &Path, tools: &Tools) -> Result<Graded, String> {
    let work = TempDir::new()?;

    for f in ch.learner_files() {
        let src = learner_dir.join(&f);
        if !src.exists() {
            return Ok(Graded::Fatal(format!(
                "Couldn't find {} in {}.\nRun `learnyoutla print` to create the starter files.",
                f,
                crate::util::pretty_path(learner_dir)
            )));
        }
        fs::copy(&src, work.path().join(&f))
            .map_err(|e| format!("couldn't copy {}: {}", src.display(), e))?;
    }
    for (name, content) in ch.fixture_files() {
        write_file(&work.path().join(name), content)?;
    }

    // PlusCal: translate the copies, so the learner's files stay as they are.
    for f in ch.learner_files().iter().filter(|f| f.ends_with(".tla")) {
        let src = fs::read_to_string(work.path().join(f)).unwrap_or_default();
        if tlc::has_pluscal(&src) {
            if let Err(why) = tlc::translate_pluscal(tools, work.path(), f)? {
                return Ok(Graded::Fatal(format!(
                    "The PlusCal translator couldn't translate {}:\n\n{}",
                    f, why
                )));
            }
        }
    }

    let mut results = Vec::new();

    if !ch.meta.expr.is_empty() {
        match expr_checks(ch, work.path(), tools)? {
            Ok(mut r) => results.append(&mut r),
            Err(fatal) => return Ok(Graded::Fatal(fatal)),
        }
    }

    for (i, m) in ch.meta.model.iter().enumerate() {
        match model_check(ch, m, i, work.path(), tools)? {
            Ok(r) => results.push(r),
            // A parse error breaks every later check the same way.
            Err(parse_error) => return Ok(Graded::Fatal(friendly_sany(&parse_error))),
        }
    }

    Ok(Graded::Report(results))
}

// ---------------------------------------------------------------------------
// Expression checks
// ---------------------------------------------------------------------------

fn one_line(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn expr_label(e: &ExprCheck) -> String {
    match (&e.expr, &e.equals, &e.holds) {
        (Some(x), Some(v), _) => format!("{} = {}", one_line(x), one_line(v)),
        (_, _, Some(h)) => one_line(h),
        _ => "?".into(),
    }
}

const LIB_MODULE: &str = "LYT_Lib";

/// Helpers live in their own module, pulled in with INSTANCE so that names
/// from TLC/Sequences can never clash with the learner's definitions.
const LIB_SOURCE: &str = "---- MODULE LYT_Lib ----
EXTENDS TLC, Sequences
Report(n, ok, actual) == PrintT(\"LYT|\" \\o ToString(n) \\o \"|\" \\o ToString(ok) \\o \"|\" \\o ToString(actual))
====
";

/// Builds a module that EXTENDS the learner's module and prints one line per
/// check: `"LYT|<n>|<TRUE/FALSE>|<actual value>"`.
fn check_module_source(ch: &Challenge) -> String {
    let mut src = format!(
        "---- MODULE {} ----\nEXTENDS {}\nLYT == INSTANCE {}\n",
        CHECK_MODULE, ch.meta.module, LIB_MODULE
    );
    for (i, e) in ch.meta.expr.iter().enumerate() {
        let n = i + 1;
        let line = match (&e.expr, &e.equals, &e.holds) {
            (Some(x), Some(v), _) => {
                let (x, v) = (one_line(x), one_line(v));
                format!("ASSUME LYT!Report({}, ({}) = ({}), {})\n", n, x, v, x)
            }
            (_, _, Some(h)) => {
                let h = one_line(h);
                format!("ASSUME LYT!Report({}, {}, {})\n", n, h, h)
            }
            _ => unreachable!("validated when loading"),
        };
        src.push_str(&line);
    }
    src.push_str("====\n");
    src
}

/// Check `n` is on line `n + 3` of the generated module.
const FIRST_CHECK_LINE: u32 = 4;

struct Printed {
    passed: bool,
    actual: String,
}

fn unescape(s: &str) -> String {
    let mut out = String::new();
    let mut chars = s.chars();
    while let Some(c) = chars.next() {
        if c == '\\' {
            match chars.next() {
                Some('n') => out.push('\n'),
                Some('t') => out.push('\t'),
                Some(o) => out.push(o),
                None => out.push('\\'),
            }
        } else {
            out.push(c);
        }
    }
    out
}

fn parse_printed(loose: &[String]) -> std::collections::BTreeMap<usize, Printed> {
    let mut map = std::collections::BTreeMap::new();
    for l in loose {
        let l = l.trim();
        let Some(body) = l.strip_prefix("\"LYT|").and_then(|s| s.strip_suffix('"')) else {
            continue;
        };
        let body = unescape(body);
        let mut parts = body.splitn(3, '|');
        let n: usize = match parts.next().and_then(|s| s.parse().ok()) {
            Some(n) => n,
            None => continue,
        };
        let passed = parts.next() == Some("TRUE");
        let actual = parts.next().unwrap_or("").to_string();
        map.insert(n, Printed { passed, actual });
    }
    map
}

fn friendly_sany(text: &str) -> String {
    // "Unknown operator: `Triple'." inside our generated module means the
    // learner hasn't defined something the checks use.
    if text.contains(&format!("of module {}", CHECK_MODULE)) {
        let mut missing: Vec<&str> = Vec::new();
        for name in text
            .split("Unknown operator: `")
            .skip(1)
            .filter_map(|s| s.split('\'').next())
        {
            if !missing.contains(&name) {
                missing.push(name);
            }
        }
        if !missing.is_empty() {
            let names = missing
                .iter()
                .map(|n| format!("`{}`", n))
                .collect::<Vec<_>>()
                .join(", ");
            return format!(
                "Your module doesn't define {}.\n(Names are case-sensitive, and operators must be defined at the top level of the module.)",
                names
            );
        }
    }
    // Drop lines that only talk about our generated modules.
    let cleaned: Vec<&str> = text
        .lines()
        .filter(|l| {
            !(l.contains(CHECK_MODULE)
                || l.contains(LIB_MODULE)
                || l.starts_with("*** Abort messages")
                || l.starts_with("Definition starting")
                || l.starts_with("Module body starting"))
        })
        .collect();
    let body = dedupe_repeat(&tlc::squeeze_blank(&cleaned.join("\n")));
    let mut msg = format!("TLA+ couldn't parse your spec:\n\n{}", body);
    if body.contains("Unknown operator") {
        msg.push_str(
            "\n\nhint: TLA+ only lets you use a name after its definition. If an operator uses itself, \
             declare it first with RECURSIVE, e.g. `RECURSIVE Sum(_)`.",
        );
    }
    msg
}

/// SANY prints the same report once for every module that imports the
/// broken one. Split the text into sections (each starting with a
/// "Semantic errors:" or "***Parse Error***" line) and drop repeats.
fn dedupe_repeat(s: &str) -> String {
    let mut sections: Vec<String> = Vec::new();
    let mut cur = String::new();
    for line in s.trim().lines() {
        let t = line.trim_start();
        if (t.starts_with("Semantic errors") || t.starts_with("***Parse Error***")) && !cur.trim().is_empty() {
            sections.push(std::mem::take(&mut cur));
        }
        cur.push_str(line);
        cur.push('\n');
    }
    if !cur.trim().is_empty() {
        sections.push(cur);
    }
    let mut seen: Vec<String> = Vec::new();
    for sec in sections {
        let key = sec.trim().to_string();
        if !seen.contains(&key) {
            seen.push(key);
        }
    }
    seen.join("\n\n")
}

fn explain_eval_error(text: &str) -> Option<&'static str> {
    if text.contains("Attempted to check equality") || text.contains("Cannot cast") {
        Some("This usually means a value has the wrong type, e.g. a number where TRUE/FALSE was expected.")
    } else if text.contains("non-enumerable") || text.contains("enumerate") {
        Some("TLC can only enumerate finite sets. Quantify over a bounded range like 0..n instead of Nat.")
    } else {
        None
    }
}

fn expr_checks(
    ch: &Challenge,
    dir: &Path,
    tools: &Tools,
) -> Result<Result<Vec<CheckResult>, String>, String> {
    write_file(&dir.join(format!("{}.tla", LIB_MODULE)), LIB_SOURCE)?;
    write_file(&dir.join(format!("{}.tla", CHECK_MODULE)), &check_module_source(ch))?;
    let cfg = dir.join(format!("{}.cfg", CHECK_MODULE));
    write_file(&cfg, ch.meta.expr_cfg.as_deref().unwrap_or(""))?;

    let raw = tlc::run_captured(
        tools,
        &TlcRun {
            dir,
            module: CHECK_MODULE,
            cfg: &cfg,
            check_deadlock: false,
            timeout: Duration::from_secs(60),
        },
    )?;
    let parsed = tlc::parse(&raw.text);
    let printed = parse_printed(&parsed.loose);

    let mut crashed_at: Option<(usize, String)> = None;
    match parsed.outcome(raw.timed_out) {
        Outcome::ParseError { text } => return Ok(Err(friendly_sany(&text))),
        Outcome::Timeout => {
            return Ok(Err(
                "TLC took longer than 60 seconds to evaluate your definitions. Is something recursing forever, or enumerating a huge set?".into(),
            ))
        }
        Outcome::AssumptionFalse { text } => {
            return Ok(Err(format!(
                "One of your own ASSUME statements is false:\n  {}",
                text
            )))
        }
        Outcome::AssumptionError { line, module, text } => {
            if module.as_deref() == Some(CHECK_MODULE) {
                let n = line.map(|l| l.saturating_sub(FIRST_CHECK_LINE) as usize + 1).unwrap_or(0);
                crashed_at = Some((n, text));
            } else {
                return Ok(Err(format!(
                    "TLC failed while evaluating an ASSUME in module {}:\n{}",
                    module.unwrap_or_else(|| "?".into()),
                    text
                )));
            }
        }
        _ => {}
    }

    let mut results = Vec::new();
    for (i, e) in ch.meta.expr.iter().enumerate() {
        let n = i + 1;
        let label = expr_label(e);
        let mut detail = Vec::new();
        let passed;
        if let Some(p) = printed.get(&n) {
            passed = p.passed;
            if !passed {
                match &e.equals {
                    Some(v) => detail.push(format!("expected {}, but got {}", one_line(v), p.actual)),
                    None => detail.push("this should be TRUE, but it's FALSE".into()),
                }
            }
        } else {
            passed = false;
            match &crashed_at {
                Some((c, text)) if *c == n => {
                    detail.push("TLC couldn't evaluate this:".into());
                    detail.extend(text.lines().map(|l| format!("  {}", l)));
                    if let Some(why) = explain_eval_error(text) {
                        detail.push(format!("hint: {}", why));
                    }
                }
                Some(_) => detail.push("not checked (an earlier check crashed)".into()),
                None => detail.push(format!(
                    "not checked; TLC said:\n{}",
                    parsed.error_text()
                )),
            }
        }
        if !passed {
            if let Some(m) = &e.message {
                detail.push(format!("hint: {}", m));
            }
        }
        results.push(CheckResult {
            label,
            passed,
            detail,
        });
    }
    Ok(Ok(results))
}

// ---------------------------------------------------------------------------
// Model checks
// ---------------------------------------------------------------------------

fn model_check(
    ch: &Challenge,
    m: &ModelCheck,
    index: usize,
    dir: &Path,
    tools: &Tools,
) -> Result<Result<CheckResult, String>, String> {
    let spec = m.spec.clone().unwrap_or_else(|| ch.meta.module.clone());
    let cfg = dir.join(format!("LYT_Model_{}.cfg", index + 1));
    write_file(&cfg, &m.cfg)?;
    let raw = tlc::run_captured(
        tools,
        &TlcRun {
            dir,
            module: &spec,
            cfg: &cfg,
            check_deadlock: m.check_deadlock,
            timeout: Duration::from_secs(m.timeout_secs),
        },
    )?;
    let outcome = tlc::parse(&raw.text).outcome(raw.timed_out);
    if let Outcome::ParseError { text } = &outcome {
        return Ok(Err(text.clone()));
    }

    let expect = m.expect.as_str();
    let mut passed = match (&outcome, expect) {
        (Outcome::Ok { .. }, "ok") => true,
        (Outcome::Invariant { name, .. }, e) if e.strip_prefix("invariant:") == Some(name.as_str()) => true,
        (Outcome::Deadlock { .. }, "deadlock") => true,
        (Outcome::Temporal { .. } | Outcome::InitialProperty { .. }, "temporal") => true,
        (Outcome::ActionProperty { name, .. }, e) if e.strip_prefix("action:") == Some(name.as_str()) => true,
        (Outcome::AssertFailed { .. }, "assert") => true,
        (
            Outcome::Invariant { .. }
            | Outcome::Deadlock { .. }
            | Outcome::Temporal { .. }
            | Outcome::ActionProperty { .. }
            | Outcome::InitialProperty { .. }
            | Outcome::AssertFailed { .. },
            "violation",
        ) => true,
        _ => false,
    };

    let mut detail = Vec::new();
    if let (Outcome::Ok { distinct }, Some(want)) = (&outcome, m.states) {
        if *distinct != Some(want) {
            passed = false;
            detail.push(format!(
                "expected exactly {} distinct states, but TLC found {}",
                want,
                distinct.map(|d| d.to_string()).unwrap_or_else(|| "an unknown number".into())
            ));
        }
    }
    if !passed {
        if detail.is_empty() {
            detail.push(format!("expected: {}", describe_expect(expect)));
            detail.extend(describe_outcome(&outcome));
        }
        // The check's hint is about the model's behavior, so it's only
        // useful when TLC actually explored it.
        let explored = !matches!(outcome, Outcome::OtherError { .. } | Outcome::Timeout | Outcome::AssumptionError { .. });
        if explored {
            if let Some(msg) = &m.message {
                detail.push(format!("hint: {}", msg));
            }
        }
    }
    Ok(Ok(CheckResult {
        label: m.name.clone(),
        passed,
        detail,
    }))
}

fn describe_expect(e: &str) -> String {
    match e {
        "ok" => "TLC finds no errors".into(),
        "deadlock" => "TLC finds a deadlock".into(),
        "temporal" => "TLC finds a temporal property violation".into(),
        "violation" => "TLC finds a bug".into(),
        "assert" => "an assert fails".into(),
        e => match (e.strip_prefix("invariant:"), e.strip_prefix("action:")) {
            (Some(name), _) => format!("TLC finds a violation of invariant {}", name),
            (_, Some(name)) => format!("TLC finds a step that violates {}", name),
            _ => e.into(),
        },
    }
}

pub fn describe_outcome(o: &Outcome) -> Vec<String> {
    let mut v = Vec::new();
    match o {
        Outcome::Ok { distinct } => v.push(format!(
            "but TLC found no errors{}",
            distinct.map(|d| format!(" ({} distinct states)", d)).unwrap_or_default()
        )),
        Outcome::Invariant { name, trace } => {
            v.push(format!("but TLC found a behavior that violates invariant {}:", name));
            v.extend(render_trace(trace));
        }
        Outcome::Deadlock { trace } => {
            v.push("but TLC reached a deadlock (a state with no possible next step):".into());
            v.extend(render_trace(trace));
        }
        Outcome::Temporal { trace } => {
            v.push("but TLC found a behavior that violates a temporal property:".into());
            v.extend(render_trace(trace));
        }
        Outcome::ActionProperty { name, trace } => {
            if name.starts_with("line ") {
                v.push("but TLC found a step that isn't allowed. It's the last step below:".into());
            } else {
                v.push(format!("but TLC found a step that violates {}. It's the last step below:", name));
            }
            v.extend(render_trace(trace));
        }
        Outcome::InitialProperty { state } => {
            v.push("but this initial state isn't allowed:".into());
            v.extend(state.iter().map(|l| format!("        {}", l)));
        }
        Outcome::AssertFailed { text, trace } => {
            v.push(format!("but an assert failed ({}):", text));
            v.extend(render_trace(trace));
        }
        Outcome::AssumptionFalse { text } => v.push(format!("but an ASSUME is false: {}", text)),
        Outcome::AssumptionError { text, .. } => {
            v.push("but TLC failed evaluating an ASSUME:".into());
            v.extend(text.lines().map(|l| format!("  {}", l)));
        }
        Outcome::ParseError { text } => {
            v.push("but TLA+ couldn't parse the spec:".into());
            v.extend(text.lines().map(|l| format!("  {}", l)));
        }
        Outcome::OtherError { text } => {
            v.push("but TLC reported an error:".into());
            v.extend(text.lines().map(|l| format!("  {}", l)));
            if let Some(why) = explain_tlc_error(text) {
                v.push(format!("hint: {}", why));
            }
        }
        Outcome::Timeout => v.push("but TLC didn't finish in time. Is the state space unbounded?".into()),
    }
    v
}

fn explain_tlc_error(text: &str) -> Option<&'static str> {
    if text.contains("cannot be a constant") || text.contains("trivially false") {
        Some("Init or Next is still a placeholder like FALSE. They need to mention the spec's variables.")
    } else if text.contains("is not assigned a value by the configuration file") {
        Some("The module declares a CONSTANT that the config doesn't give a value. Did you add a CONSTANT the challenge didn't ask for?")
    } else if text.contains("was not assigned") || text.contains("not completely specified") || text.contains("is not defined") && text.contains("variable") {
        Some("Some action doesn't say what happens to every variable. Add the missing ones with UNCHANGED.")
    } else if text.contains("Attempted to apply") || text.contains("Attempted to check equality") || text.contains("Cannot cast") {
        Some("A value has the wrong type somewhere, or a function is applied outside its domain. TypeOK helps find these.")
    } else if text.contains("Tail of empty") || text.contains("Head of empty") || text.contains("empty sequence") {
        Some("Head and Tail of an empty sequence are errors. Guard the action with a check that the sequence isn't empty.")
    } else if text.contains("CHOOSE") {
        Some("A CHOOSE found nothing that satisfies its condition.")
    } else {
        None
    }
}

pub fn render_trace(trace: &[TraceStep]) -> Vec<String> {
    let mut v = Vec::new();
    for (i, s) in trace.iter().enumerate() {
        v.push(format!("  {:>2}. {}", i + 1, s.action));
        for a in &s.assignments {
            v.push(format!("        {}", a));
        }
    }
    v
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dedupes_repeated_reports() {
        let one = "Semantic errors:\n\n*** Errors: 1\n\nUnknown operator: `Sum'.";
        let three = format!("{}\n\n{}\n\n{}\n", one, one, one);
        assert_eq!(dedupe_repeat(&three), one);
        assert_eq!(dedupe_repeat("a\nb\nc"), "a\nb\nc");
    }

    #[test]
    fn parses_printed_lines() {
        let loose = vec![
            "\"LYT|1|TRUE|4\"".to_string(),
            "\"LYT|2|FALSE|{\\\"a\\\", \\\"b\\\"}\"".to_string(),
            "\"LYT|3|TRUE|\"".to_string(),
            "noise".to_string(),
        ];
        let m = parse_printed(&loose);
        assert!(m[&1].passed);
        assert_eq!(m[&1].actual, "4");
        assert!(!m[&2].passed);
        assert_eq!(m[&2].actual, "{\"a\", \"b\"}");
        assert!(m[&3].passed);
    }
}
