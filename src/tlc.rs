//! Finding Java, fetching the pinned `tla2tools.jar`, running TLC and
//! turning its `-tool` output into something structured.

use crate::util::TempDir;
use sha2::{Digest, Sha256};
use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

pub const TLA_TOOLS_VERSION: &str = "1.7.4";
pub const JAR_URL: &str =
    "https://github.com/tlaplus/tlaplus/releases/download/v1.7.4/tla2tools.jar";
pub const JAR_SHA256: &str = "936a262061c914694dfd669a543be24573c45d5aa0ff20a8b96b23d01e050e88";
pub const JAR_SIZE: &str = "2.2 MB";
pub const MIN_JAVA: u32 = 11;

// ---------------------------------------------------------------------------
// Locations
// ---------------------------------------------------------------------------

/// `~/.learnyoutla`, or `$LEARNYOUTLA_HOME` if set.
pub fn home_dir() -> PathBuf {
    if let Some(h) = std::env::var_os("LEARNYOUTLA_HOME") {
        return PathBuf::from(h);
    }
    let base = std::env::var_os("HOME")
        .or_else(|| std::env::var_os("USERPROFILE"))
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."));
    base.join(".learnyoutla")
}

pub fn default_jar_path() -> PathBuf {
    home_dir()
        .join("tools")
        .join(format!("tla2tools-{}.jar", TLA_TOOLS_VERSION))
}

// ---------------------------------------------------------------------------
// Java
// ---------------------------------------------------------------------------

pub struct Java {
    pub path: PathBuf,
    pub version: String,
    pub major: u32,
}

fn java_command() -> PathBuf {
    if let Some(h) = std::env::var_os("JAVA_HOME") {
        let exe = if cfg!(windows) { "java.exe" } else { "java" };
        let p = PathBuf::from(h).join("bin").join(exe);
        if p.exists() {
            return p;
        }
    }
    PathBuf::from("java")
}

pub fn find_java() -> Result<Java, String> {
    let path = java_command();
    let install_hint = format!(
        "Install Java {}+ (for example from https://adoptium.net) and make sure `java` is on your PATH, or set JAVA_HOME.",
        MIN_JAVA
    );
    let out = Command::new(&path)
        .arg("-version")
        .output()
        .map_err(|e| format!("couldn't run `{}`: {}.\n{}", path.display(), e, install_hint))?;
    let text = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stderr),
        String::from_utf8_lossy(&out.stdout)
    );
    if !out.status.success() {
        return Err(format!(
            "`{} -version` failed:\n{}\n{}",
            path.display(),
            text.trim(),
            install_hint
        ));
    }
    let version = text.split('"').nth(1).unwrap_or("unknown").to_string();
    let major = parse_java_major(&version);
    Ok(Java {
        path,
        version,
        major,
    })
}

fn parse_java_major(v: &str) -> u32 {
    let mut parts = v.split(|c: char| !c.is_ascii_digit());
    let first: u32 = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    if first == 1 {
        // Old scheme: 1.8.0_292 means Java 8.
        parts.next().and_then(|s| s.parse().ok()).unwrap_or(0)
    } else {
        first
    }
}

// ---------------------------------------------------------------------------
// tla2tools.jar
// ---------------------------------------------------------------------------

pub enum JarState {
    /// The pinned jar is present and its checksum matches.
    Ready(PathBuf),
    /// The user pointed LEARNYOUTLA_JAR at their own jar.
    Override(PathBuf),
    Missing(PathBuf),
    Corrupt(PathBuf, String),
}

pub fn sha256_file(p: &Path) -> Result<String, String> {
    let bytes = fs::read(p).map_err(|e| format!("couldn't read {}: {}", p.display(), e))?;
    let digest = Sha256::digest(&bytes);
    Ok(digest.iter().map(|b| format!("{:02x}", b)).collect())
}

pub fn jar_state() -> JarState {
    if let Some(p) = std::env::var_os("LEARNYOUTLA_JAR") {
        return JarState::Override(PathBuf::from(p));
    }
    let p = default_jar_path();
    if !p.exists() {
        return JarState::Missing(p);
    }
    match sha256_file(&p) {
        Ok(h) if h == JAR_SHA256 => JarState::Ready(p),
        Ok(h) => JarState::Corrupt(p, format!("checksum is {}", h)),
        Err(e) => JarState::Corrupt(p, e),
    }
}

pub fn download_jar(dest: &Path) -> Result<(), String> {
    let dir = dest.parent().unwrap();
    fs::create_dir_all(dir).map_err(|e| format!("couldn't create {}: {}", dir.display(), e))?;
    let part = dest.with_extension("jar.part");
    eprintln!(
        "Downloading the TLA+ tools (tla2tools.jar v{}, {}) from github.com/tlaplus …",
        TLA_TOOLS_VERSION, JAR_SIZE
    );
    let manual = format!(
        "You can download it yourself from {} and save it as {}",
        JAR_URL,
        dest.display()
    );
    let status = Command::new("curl")
        .args(["-fL", "--progress-bar", "-o"])
        .arg(&part)
        .arg(JAR_URL)
        .status()
        .map_err(|e| format!("couldn't run curl ({}).\n{}", e, manual))?;
    if !status.success() {
        let _ = fs::remove_file(&part);
        return Err(format!("the download failed.\n{}", manual));
    }
    let got = sha256_file(&part)?;
    if got != JAR_SHA256 {
        let _ = fs::remove_file(&part);
        return Err(format!(
            "the downloaded jar has the wrong checksum (expected {}, got {}). Not using it.",
            JAR_SHA256, got
        ));
    }
    fs::rename(&part, dest).map_err(|e| format!("couldn't move jar into place: {}", e))?;
    eprintln!("Saved to {}", dest.display());
    Ok(())
}

pub struct Tools {
    pub java: PathBuf,
    pub jar: PathBuf,
}

/// Everything needed to run TLC, downloading the jar if necessary.
pub fn tools() -> Result<Tools, String> {
    let java = find_java()?;
    if java.major < MIN_JAVA {
        return Err(format!(
            "TLC needs Java {} or newer, but `{}` is Java {} ({}).",
            MIN_JAVA,
            java.path.display(),
            java.major,
            java.version
        ));
    }
    let jar = match jar_state() {
        JarState::Ready(p) => p,
        JarState::Override(p) => {
            if !p.exists() {
                return Err(format!(
                    "LEARNYOUTLA_JAR points at {}, which doesn't exist.",
                    p.display()
                ));
            }
            p
        }
        JarState::Missing(p) => {
            download_jar(&p)?;
            p
        }
        JarState::Corrupt(p, why) => {
            eprintln!("{} looks damaged ({}); fetching it again.", p.display(), why);
            let _ = fs::remove_file(&p);
            download_jar(&p)?;
            p
        }
    };
    Ok(Tools {
        java: java.path,
        jar,
    })
}

// ---------------------------------------------------------------------------
// Running TLC
// ---------------------------------------------------------------------------

pub struct TlcRun<'a> {
    /// Directory holding the .tla and .cfg files.
    pub dir: &'a Path,
    /// Module to check (without `.tla`).
    pub module: &'a str,
    /// Path of the config file, relative to `dir` or absolute.
    pub cfg: &'a Path,
    pub check_deadlock: bool,
    pub timeout: Duration,
}

fn base_command(tools: &Tools, run: &TlcRun, metadir: &Path) -> Command {
    let mut c = Command::new(&tools.java);
    c.current_dir(run.dir)
        .arg("-XX:+UseParallelGC")
        .arg("-cp")
        .arg(&tools.jar)
        .arg("tlc2.TLC")
        .arg("-nowarning")
        .args(["-workers", "1"])
        .arg("-metadir")
        .arg(metadir)
        .arg("-config")
        .arg(run.cfg);
    if !run.check_deadlock {
        // Confusingly, `-deadlock` turns deadlock checking OFF.
        c.arg("-deadlock");
    }
    c
}

pub struct RawOutput {
    pub text: String,
    pub timed_out: bool,
}

/// Runs TLC in `-tool` mode and captures its output for parsing.
pub fn run_captured(tools: &Tools, run: &TlcRun) -> Result<RawOutput, String> {
    let meta = TempDir::new()?;
    let mut cmd = base_command(tools, run, meta.path());
    cmd.arg("-tool")
        .arg(format!("{}.tla", run.module))
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let mut child = cmd
        .spawn()
        .map_err(|e| format!("couldn't start Java: {}", e))?;

    let mut so = child.stdout.take().unwrap();
    let mut se = child.stderr.take().unwrap();
    let t_out = std::thread::spawn(move || {
        let mut b = Vec::new();
        let _ = so.read_to_end(&mut b);
        b
    });
    let t_err = std::thread::spawn(move || {
        let mut b = Vec::new();
        let _ = se.read_to_end(&mut b);
        b
    });

    let start = Instant::now();
    let mut timed_out = false;
    loop {
        match child.try_wait() {
            Ok(Some(_)) => break,
            Ok(None) => {
                if start.elapsed() > run.timeout {
                    let _ = child.kill();
                    let _ = child.wait();
                    timed_out = true;
                    break;
                }
                std::thread::sleep(Duration::from_millis(20));
            }
            Err(e) => return Err(format!("waiting for TLC failed: {}", e)),
        }
    }
    let mut text = String::from_utf8_lossy(&t_out.join().unwrap_or_default()).to_string();
    text.push('\n');
    text.push_str(&String::from_utf8_lossy(&t_err.join().unwrap_or_default()));
    Ok(RawOutput { text, timed_out })
}

/// Does this file contain a PlusCal algorithm?
pub fn has_pluscal(src: &str) -> bool {
    src.contains("--algorithm") || src.contains("--fair algorithm")
}

/// Runs the PlusCal translator on `dir/file` in place. On failure, returns
/// the translator's explanation.
pub fn translate_pluscal(tools: &Tools, dir: &Path, file: &str) -> Result<Result<(), String>, String> {
    let out = Command::new(&tools.java)
        .current_dir(dir)
        .arg("-cp")
        .arg(&tools.jar)
        .arg("pcal.trans")
        .arg("-nocfg")
        .arg(file)
        .stdin(Stdio::null())
        .output()
        .map_err(|e| format!("couldn't start Java: {}", e))?;
    let stem = file.strip_suffix(".tla").unwrap_or(file);
    let _ = std::fs::remove_file(dir.join(format!("{}.old", stem)));
    if out.status.success() {
        return Ok(Ok(()));
    }
    let mut text = String::from_utf8_lossy(&out.stdout).to_string();
    text.push_str(&String::from_utf8_lossy(&out.stderr));
    let lines: Vec<&str> = text
        .lines()
        .filter(|l| {
            let t = l.trim();
            !(t.starts_with("pcal.trans Version") || t.starts_with("Unrecoverable error") || t.is_empty())
        })
        .map(|l| l.trim_start_matches(" -- "))
        .collect();
    Ok(Err(lines.join("\n")))
}

/// Runs TLC with its normal, human-oriented output going straight to the
/// terminal. Used by `learnyoutla run`.
pub fn run_interactive(tools: &Tools, run: &TlcRun, file: &Path, extra: &[String]) -> Result<bool, String> {
    let meta = TempDir::new()?;
    let mut cmd = base_command(tools, run, meta.path());
    cmd.args(extra).arg(file);
    let status = cmd
        .status()
        .map_err(|e| format!("couldn't start Java: {}", e))?;
    Ok(status.success())
}

// ---------------------------------------------------------------------------
// Parsing `-tool` output
// ---------------------------------------------------------------------------

pub mod code {
    pub const ASSUMPTION_FALSE: u32 = 2104;
    pub const ASSUMPTION_ERROR: u32 = 2105;
    pub const INVARIANT_VIOLATED: u32 = 2110;
    pub const INITIAL_PROPERTY_VIOLATED: u32 = 2108;
    pub const ACTION_PROPERTY_VIOLATED: u32 = 2112;
    pub const DEADLOCK: u32 = 2114;
    pub const ASSERT_FAILED: u32 = 2132;
    pub const TEMPORAL_VIOLATED: u32 = 2116;
    pub const BACK_TO_STATE: u32 = 2122;
    pub const SUCCESS: u32 = 2193;
    pub const STATS: u32 = 2199;
    pub const STATE: u32 = 2217;
    pub const STUTTER: u32 = 2218;
    pub const PARSE_FAILED: u32 = 3002;
}

#[derive(Debug, Clone)]
pub struct Msg {
    pub code: u32,
    pub severity: u32,
    pub text: String,
}

#[derive(Debug, Default)]
pub struct Parsed {
    pub msgs: Vec<Msg>,
    /// Lines printed outside any message: SANY errors, `PrintT` output, …
    pub loose: Vec<String>,
}

const START: &str = "@!@!@STARTMSG ";
const END: &str = "@!@!@ENDMSG ";

pub fn parse(output: &str) -> Parsed {
    let mut parsed = Parsed::default();
    let mut current: Option<Msg> = None;
    for line in output.lines() {
        if let Some(pos) = line.find(START) {
            let before = &line[..pos];
            if !before.trim().is_empty() {
                parsed.loose.push(before.to_string());
            }
            if let Some(m) = current.take() {
                parsed.msgs.push(m);
            }
            let spec = &line[pos + START.len()..];
            let spec = spec.split(' ').next().unwrap_or("");
            let mut it = spec.split(':');
            let code = it.next().and_then(|s| s.parse().ok()).unwrap_or(0);
            let severity = it.next().and_then(|s| s.parse().ok()).unwrap_or(0);
            current = Some(Msg {
                code,
                severity,
                text: String::new(),
            });
        } else if line.contains(END) {
            if let Some(m) = current.take() {
                parsed.msgs.push(m);
            }
        } else if let Some(m) = current.as_mut() {
            if !m.text.is_empty() {
                m.text.push('\n');
            }
            m.text.push_str(line);
        } else {
            parsed.loose.push(line.to_string());
        }
    }
    if let Some(m) = current.take() {
        parsed.msgs.push(m);
    }
    parsed
}

#[derive(Debug, Clone)]
pub struct TraceStep {
    /// e.g. "Initial predicate", "Next (A.tla line 5)", "Stuttering"
    pub action: String,
    pub assignments: Vec<String>,
}

#[derive(Debug)]
pub enum Outcome {
    Ok { distinct: Option<u64> },
    Invariant { name: String, trace: Vec<TraceStep> },
    Deadlock { trace: Vec<TraceStep> },
    Temporal { trace: Vec<TraceStep> },
    /// A `[][A]_v` property listed under PROPERTY was violated.
    ActionProperty { name: String, trace: Vec<TraceStep> },
    /// A property under PROPERTY is false in an initial state.
    InitialProperty { state: Vec<String> },
    /// `Assert(FALSE, msg)` was evaluated (PlusCal's `assert`).
    AssertFailed { text: String, trace: Vec<TraceStep> },
    AssumptionFalse { text: String },
    AssumptionError { line: Option<u32>, module: Option<String>, text: String },
    ParseError { text: String },
    OtherError { text: String },
    Timeout,
}

impl Parsed {
    fn has(&self, code: u32) -> bool {
        self.msgs.iter().any(|m| m.code == code)
    }
    fn find(&self, code: u32) -> Option<&Msg> {
        self.msgs.iter().find(|m| m.code == code)
    }

    /// Text SANY printed (parse and semantic errors), minus progress noise.
    pub fn sany_text(&self) -> String {
        let lines: Vec<&str> = self
            .loose
            .iter()
            .map(|s| s.as_str())
            .filter(|l| {
                !(l.starts_with("Parsing file")
                    || l.starts_with("Semantic processing")
                    || l.starts_with("<<\"LYT\"")
                    || l.contains("tla2sany.semantic.AbortException")
                    || l.starts_with("Residual stack trace")
                    || l.starts_with("ExtendableExpr")
                    || l.starts_with("Expression starting")
                    || l.starts_with("Some << -- >>"))
            })
            .collect();
        squeeze_blank(&lines.join("\n"))
    }

    pub fn distinct_states(&self) -> Option<u64> {
        let m = self.find(code::STATS)?;
        // "18 states generated, 12 distinct states found, 0 states left on queue."
        let part = m.text.split(", ").find(|p| p.contains("distinct states found"))?;
        part.split_whitespace()
            .next()?
            .replace(',', "")
            .parse()
            .ok()
    }

    pub fn trace(&self) -> Vec<TraceStep> {
        let mut steps = Vec::new();
        for m in &self.msgs {
            match m.code {
                code::STATE => {
                    let mut lines = m.text.lines();
                    let header = lines.next().unwrap_or("");
                    let assignments = lines
                        .map(|l| l.trim())
                        .filter(|l| !l.is_empty())
                        .map(|l| l.trim_start_matches("/\\ ").to_string())
                        .collect();
                    steps.push(TraceStep {
                        action: describe_action(header),
                        assignments,
                    });
                }
                code::STUTTER => steps.push(TraceStep {
                    action: "Stuttering (nothing changes, forever)".into(),
                    assignments: vec![],
                }),
                code::BACK_TO_STATE => {
                    // "1: Back to state: <Change line 8, ... of module M>"
                    let t = m.text.trim();
                    let target = t
                        .split_once(':')
                        .and_then(|(n, _)| n.trim().parse::<usize>().ok())
                        .or_else(|| {
                            t.trim_end_matches('.')
                                .rsplit(' ')
                                .next()
                                .and_then(|n| n.parse::<usize>().ok())
                        });
                    // In `-tool` output the number is the state the loop returns to.
                    let action = match target {
                        Some(n) if n <= steps.len() => {
                            format!("Then back to state {} (and round the loop forever)", n)
                        }
                        _ => "Then back to an earlier state (and round the loop forever)".to_string(),
                    };
                    steps.push(TraceStep {
                        action,
                        assignments: vec![],
                    })
                }
                _ => {}
            }
        }
        steps
    }

    pub fn error_text(&self) -> String {
        let t: Vec<String> = self
            .msgs
            .iter()
            .filter(|m| m.severity > 0 && !m.text.trim().is_empty())
            .map(|m| m.text.trim().to_string())
            .collect();
        if t.is_empty() {
            let tail: Vec<&String> = self.loose.iter().rev().take(15).collect();
            tail.into_iter().rev().cloned().collect::<Vec<_>>().join("\n")
        } else {
            t.join("\n")
        }
    }

    pub fn outcome(&self, timed_out: bool) -> Outcome {
        if timed_out {
            return Outcome::Timeout;
        }
        if self.has(code::PARSE_FAILED) {
            return Outcome::ParseError {
                text: self.sany_text(),
            };
        }
        if let Some(m) = self.find(code::ASSUMPTION_FALSE) {
            return Outcome::AssumptionFalse {
                text: m.text.trim().to_string(),
            };
        }
        if let Some(i) = self.msgs.iter().position(|m| m.code == code::ASSUMPTION_ERROR) {
            let first = &self.msgs[i];
            // "Evaluating assumption line 3, col 8 to line 3, col 44 of module T3 failed."
            let line = first
                .text
                .split("line ")
                .nth(1)
                .and_then(|s| s.split(',').next())
                .and_then(|s| s.trim().parse().ok());
            let module = first
                .text
                .split("of module ")
                .nth(1)
                .and_then(|s| s.split_whitespace().next())
                .map(|s| s.to_string());
            // The explanation is either the rest of this message, or the
            // message that follows it.
            let own: Vec<&str> = first.text.lines().skip(1).collect();
            let text = if own.iter().any(|l| !l.trim().is_empty()) {
                own.join("\n").trim().to_string()
            } else {
                self.msgs[i + 1..]
                    .iter()
                    .find(|m| !m.text.trim().is_empty() && ![2185, 2186, 2199, 2200].contains(&m.code))
                    .map(|m| m.text.trim().to_string())
                    .unwrap_or_default()
            };
            return Outcome::AssumptionError { line, module, text };
        }
        if let Some(m) = self.find(code::INVARIANT_VIOLATED) {
            let name = m
                .text
                .trim()
                .strip_prefix("Invariant ")
                .and_then(|s| s.strip_suffix(" is violated."))
                .unwrap_or(m.text.trim())
                .to_string();
            return Outcome::Invariant {
                name,
                trace: self.trace(),
            };
        }
        if let Some(m) = self.find(code::INITIAL_PROPERTY_VIOLATED) {
            let state = m
                .text
                .lines()
                .skip(1)
                .map(|l| l.trim().trim_start_matches("/\\ ").to_string())
                .filter(|l| !l.is_empty())
                .collect();
            return Outcome::InitialProperty { state };
        }
        if let Some(m) = self.find(code::ACTION_PROPERTY_VIOLATED) {
            let name = m
                .text
                .trim()
                .strip_prefix("Action property ")
                .and_then(|s| s.strip_suffix(" is violated."))
                .unwrap_or(m.text.trim())
                .to_string();
            return Outcome::ActionProperty {
                name,
                trace: self.trace(),
            };
        }
        if let Some(m) = self.find(code::ASSERT_FAILED) {
            let text = m
                .text
                .lines()
                .skip(1)
                .collect::<Vec<_>>()
                .join(" ")
                .trim()
                .trim_matches('"')
                .to_string();
            return Outcome::AssertFailed {
                text,
                trace: self.trace(),
            };
        }
        if self.has(code::DEADLOCK) {
            return Outcome::Deadlock {
                trace: self.trace(),
            };
        }
        if self.has(code::TEMPORAL_VIOLATED) {
            return Outcome::Temporal {
                trace: self.trace(),
            };
        }
        if self.has(code::SUCCESS) {
            return Outcome::Ok {
                distinct: self.distinct_states(),
            };
        }
        Outcome::OtherError {
            text: self.error_text(),
        }
    }
}

/// "<Next line 5, col 12 to line 5, col 45 of module A>" -> "Next (A.tla line 5)"
fn describe_action(header: &str) -> String {
    let h = header
        .split_once(": ")
        .map(|(_, r)| r)
        .unwrap_or(header)
        .trim()
        .trim_start_matches('<')
        .trim_end_matches('>');
    if h == "Initial predicate" {
        return h.to_string();
    }
    match h.split_once(" line ") {
        Some((name, rest)) => {
            let line = rest.split(',').next().unwrap_or("?");
            let module = rest.rsplit("of module ").next().unwrap_or("").trim();
            if module.starts_with("LYT_") {
                // A step of one of the course's hidden reference specs.
                format!("{} (reference spec)", name)
            } else if module.is_empty() || !rest.contains("of module ") {
                format!("{} (line {})", name, line)
            } else {
                format!("{} ({}.tla line {})", name, module, line)
            }
        }
        None => h.to_string(),
    }
}

pub fn squeeze_blank(s: &str) -> String {
    let mut out = Vec::new();
    let mut blank = false;
    for l in s.lines() {
        if l.trim().is_empty() {
            if !blank && !out.is_empty() {
                out.push("");
            }
            blank = true;
        } else {
            out.push(l);
            blank = false;
        }
    }
    out.join("\n").trim().to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn java_versions() {
        assert_eq!(parse_java_major("25.0.2"), 25);
        assert_eq!(parse_java_major("1.8.0_292"), 8);
        assert_eq!(parse_java_major("11"), 11);
        assert_eq!(parse_java_major("17-ea"), 17);
    }

    #[test]
    fn parses_invariant_violation() {
        let out = "@!@!@STARTMSG 2110:1 @!@!@\nInvariant Inv is violated.\n@!@!@ENDMSG 2110 @!@!@\n\
                   @!@!@STARTMSG 2217:4 @!@!@\n1: <Initial predicate>\n/\\ x = 0\n\n@!@!@ENDMSG 2217 @!@!@\n\
                   @!@!@STARTMSG 2217:4 @!@!@\n2: <Next line 5, col 12 to line 5, col 45 of module A>\n/\\ x = 1\n@!@!@ENDMSG 2217 @!@!@\n";
        match parse(out).outcome(false) {
            Outcome::Invariant { name, trace } => {
                assert_eq!(name, "Inv");
                assert_eq!(trace.len(), 2);
                assert_eq!(trace[1].action, "Next (A.tla line 5)");
                assert_eq!(trace[1].assignments, vec!["x = 1".to_string()]);
            }
            o => panic!("unexpected {:?}", o),
        }
    }

    #[test]
    fn parses_action_property_and_assert() {
        let out = "@!@!@STARTMSG 2112:1 @!@!@\nAction property ActProp is violated.\n@!@!@ENDMSG 2112 @!@!@\n";
        match parse(out).outcome(false) {
            Outcome::ActionProperty { name, .. } => assert_eq!(name, "ActProp"),
            o => panic!("{:?}", o),
        }
        let out = "@!@!@STARTMSG 2132:1 @!@!@\nThe first argument of Assert evaluated to FALSE; the second argument was:\n\"Failure of assertion at line 7, column 10.\"\n@!@!@ENDMSG 2132 @!@!@\n";
        match parse(out).outcome(false) {
            Outcome::AssertFailed { text, .. } => assert_eq!(text, "Failure of assertion at line 7, column 10."),
            o => panic!("{:?}", o),
        }
    }

    #[test]
    fn parses_success_and_states() {
        let out = "@!@!@STARTMSG 2193:0 @!@!@\nModel checking completed. No error has been found.\n@!@!@ENDMSG 2193 @!@!@\n\
                   @!@!@STARTMSG 2199:0 @!@!@\n1,018 states generated, 1,012 distinct states found, 0 states left on queue.\n@!@!@ENDMSG 2199 @!@!@\n";
        match parse(out).outcome(false) {
            Outcome::Ok { distinct } => assert_eq!(distinct, Some(1012)),
            o => panic!("unexpected {:?}", o),
        }
    }

    #[test]
    fn parses_assumption_error_location() {
        let out = "@!@!@STARTMSG 2105:1 @!@!@\nEvaluating assumption line 7, col 8 to line 7, col 44 of module LYT_Checks failed.\n@!@!@ENDMSG 2105 @!@!@\n\
                   @!@!@STARTMSG 2154:0 @!@!@\nboom\n@!@!@ENDMSG 2154 @!@!@\n";
        match parse(out).outcome(false) {
            Outcome::AssumptionError { line, module, text } => {
                assert_eq!(line, Some(7));
                assert_eq!(module.as_deref(), Some("LYT_Checks"));
                assert_eq!(text, "boom");
            }
            o => panic!("unexpected {:?}", o),
        }
    }
}
