//! Terminal styling. Colors are disabled when stdout isn't a terminal or
//! when NO_COLOR is set.

use std::io::IsTerminal;
use std::sync::OnceLock;

fn enabled() -> bool {
    static E: OnceLock<bool> = OnceLock::new();
    *E.get_or_init(|| std::env::var_os("NO_COLOR").is_none() && std::io::stdout().is_terminal())
}

fn paint(code: &str, s: &str) -> String {
    if enabled() {
        format!("\x1b[{}m{}\x1b[0m", code, s)
    } else {
        s.to_string()
    }
}

pub fn bold(s: &str) -> String {
    paint("1", s)
}
pub fn dim(s: &str) -> String {
    paint("2", s)
}
pub fn red(s: &str) -> String {
    paint("31", s)
}
pub fn green(s: &str) -> String {
    paint("32", s)
}
pub fn yellow(s: &str) -> String {
    paint("33", s)
}
pub fn magenta(s: &str) -> String {
    paint("35", s)
}
pub fn cyan(s: &str) -> String {
    paint("36", s)
}

pub const PASS: &str = "✓";
pub const FAIL: &str = "✗";

pub fn banner() -> String {
    let line = "─".repeat(46);
    format!(
        "{}\n  {}\n  {}\n{}",
        magenta(&line),
        bold(&magenta("L E A R N   Y O U   T L A +")),
        dim("for much win, one behavior at a time"),
        magenta(&line)
    )
}

/// A very small Markdown renderer: headings, fenced code, `inline code`
/// and **bold**. Good enough for challenge READMEs in a terminal.
pub fn render_markdown(md: &str) -> String {
    let mut out = String::new();
    let mut in_code = false;
    for line in md.lines() {
        let trimmed = line.trim_start();
        if trimmed.starts_with("```") {
            in_code = !in_code;
            continue;
        }
        if in_code {
            out.push_str("    ");
            out.push_str(&cyan(line));
        } else if let Some(h) = trimmed.strip_prefix("# ") {
            out.push_str(&bold(&magenta(&h.to_uppercase())));
        } else if let Some(h) = trimmed.strip_prefix("## ") {
            out.push_str(&bold(&cyan(h)));
        } else if let Some(h) = trimmed.strip_prefix("### ") {
            out.push_str(&bold(h));
        } else if trimmed.starts_with("> ") {
            out.push_str(&yellow("│ "));
            out.push_str(&inline(&trimmed[2..]));
        } else {
            out.push_str(&inline(line));
        }
        out.push('\n');
    }
    out
}

fn inline(s: &str) -> String {
    let mut out = String::new();
    let mut rest = s;
    while !rest.is_empty() {
        if let Some(after) = rest.strip_prefix('`') {
            if let Some(end) = after.find('`') {
                out.push_str(&yellow(&after[..end]));
                rest = &after[end + 1..];
                continue;
            }
        }
        if let Some(after) = rest.strip_prefix("**") {
            if let Some(end) = after.find("**") {
                out.push_str(&bold(&after[..end]));
                rest = &after[end + 2..];
                continue;
            }
        }
        let ch = rest.chars().next().unwrap();
        out.push(ch);
        rest = &rest[ch.len_utf8()..];
    }
    out
}
