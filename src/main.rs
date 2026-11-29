mod challenges;
mod grade;
mod state;
mod tlc;
mod ui;
mod util;

use challenges::Challenge;
use grade::Graded;
use state::Progress;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::time::Duration;

const USAGE: &str = "\
Usage: learnyoutla [command]

  (no command)        show the challenge list and your progress
  print               print the current challenge (and create its starter files)
  verify [dir]        check your solution to the current challenge
  run [dir|file.tla] [-- ...]
                      run TLC on your spec yourself (extra args go to TLC)
  translate [dir|file.tla]
                      translate the PlusCal in your spec to TLA+, in place
  hint                reveal the next hint for the current challenge
  solution            show the reference solution (after you pass)
  next                move on to the next unfinished challenge
  select <n|name>     jump to a challenge
  reset               forget all progress
  doctor              check Java and the TLA+ tools (downloads them if needed)
  help                show this message

Your work lives in one folder per challenge, created in the directory you
run `learnyoutla print` from. Progress is kept in ~/.learnyoutla.
";

type CmdResult = Result<bool, String>;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let rest = if args.len() > 1 { &args[1..] } else { &[][..] };
    let flag = |f: &str| rest.iter().any(|a| a == f);

    let res = match args.first().map(|s| s.as_str()) {
        None | Some("menu") | Some("list") | Some("ls") => cmd_menu(),
        Some("print") | Some("current") => cmd_print(),
        Some("verify") | Some("check") => cmd_verify(rest.first().map(PathBuf::from)),
        Some("run") => cmd_run(rest),
        Some("translate") => cmd_translate(rest.first().map(PathBuf::from)),
        Some("hint") => cmd_hint(),
        Some("solution") => cmd_solution(flag("--force")),
        Some("next") => cmd_next(),
        Some("select") => match rest.first() {
            Some(k) => cmd_select(k),
            None => Err("which challenge? e.g. `learnyoutla select 3`".into()),
        },
        Some("reset") => cmd_reset(flag("--yes") || flag("-y")),
        Some("doctor") => cmd_doctor(),
        Some("dev") => cmd_dev(rest),
        Some("help") | Some("-h") | Some("--help") => {
            print!("{}", USAGE);
            Ok(true)
        }
        Some("version") | Some("-V") | Some("--version") => {
            println!(
                "learnyoutla {} (TLA+ tools v{})",
                env!("CARGO_PKG_VERSION"),
                tlc::TLA_TOOLS_VERSION
            );
            Ok(true)
        }
        Some(other) => Err(format!(
            "unknown command `{}`. Run `learnyoutla help` for the list.",
            other
        )),
    };

    match res {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::from(1),
        Err(e) => {
            eprintln!("{} {}", ui::red(&ui::bold("error:")), e);
            ExitCode::from(2)
        }
    }
}

// ---------------------------------------------------------------------------
// Helpers
// ---------------------------------------------------------------------------

fn current<'a>(all: &'a [Challenge], p: &Progress) -> &'a Challenge {
    p.current
        .as_deref()
        .and_then(|id| all.iter().find(|c| c.id == id))
        .or_else(|| all.iter().find(|c| !p.is_done(c.id)))
        .unwrap_or(&all[0])
}

fn cwd() -> Result<PathBuf, String> {
    std::env::current_dir().map_err(|e| format!("can't read the current directory: {}", e))
}

/// Where the learner's files for `ch` live.
fn learner_dir(ch: &Challenge, explicit: Option<PathBuf>) -> Result<PathBuf, String> {
    if let Some(p) = explicit {
        return Ok(if p.is_file() {
            p.parent().map(Path::to_path_buf).unwrap_or_else(|| PathBuf::from("."))
        } else {
            p
        });
    }
    let cwd = cwd()?;
    if cwd.file_name().map(|n| n == ch.id).unwrap_or(false) {
        return Ok(cwd);
    }
    let sub = cwd.join(ch.id);
    if sub.exists() {
        return Ok(sub);
    }
    let main_file = ch.learner_files().into_iter().next().unwrap_or_default();
    if cwd.join(&main_file).exists() {
        return Ok(cwd);
    }
    Ok(sub)
}

/// Creates `./<id>/` with the starter files, never overwriting anything.
/// For `run` and `translate`: the folder and module to work on. The optional
/// argument may be a folder, or a `.tla` file (in the current directory or
/// in the challenge folder), which picks that module instead of the
/// challenge's main one.
fn target_module(ch: &Challenge, explicit: Option<PathBuf>) -> Result<(PathBuf, String), String> {
    if let Some(p) = &explicit {
        if p.extension().map(|e| e == "tla").unwrap_or(false) {
            let module = p
                .file_stem()
                .map(|s| s.to_string_lossy().to_string())
                .unwrap_or_default();
            let dir = if p.exists() {
                p.parent()
                    .filter(|d| !d.as_os_str().is_empty())
                    .map(Path::to_path_buf)
                    .unwrap_or_else(|| PathBuf::from("."))
            } else {
                learner_dir(ch, None)?
            };
            return Ok((dir, module));
        }
    }
    Ok((learner_dir(ch, explicit)?, ch.meta.module.clone()))
}

fn scaffold(ch: &Challenge) -> Result<(PathBuf, Vec<String>), String> {
    let dir = learner_dir(ch, None)?;
    let mut created = Vec::new();
    for (name, content) in ch.starter_files() {
        let p = dir.join(name);
        if !p.exists() {
            util::write_file(&p, content)?;
            created.push(util::pretty_path(&p));
        }
    }
    Ok((dir, created))
}

fn header(ch: &Challenge, total: usize) -> String {
    format!(
        "{}  {}  {}",
        ui::bold(&ui::magenta(&format!("Challenge {} of {:02}", ch.label(), total))),
        ui::bold(&ch.meta.title),
        ui::dim(&format!("· {}", ch.meta.part))
    )
}

// ---------------------------------------------------------------------------
// Commands
// ---------------------------------------------------------------------------

fn cmd_menu() -> CmdResult {
    let all = challenges::all();
    let p = Progress::load();
    let cur = current(&all, &p).id;
    println!("{}\n", ui::banner());
    let mut part = "";
    for c in &all {
        if c.meta.part != part {
            part = &c.meta.part;
            println!("  {}", ui::bold(&ui::cyan(part)));
        }
        let mark = if p.is_done(c.id) {
            ui::green(ui::PASS)
        } else {
            ui::dim("·")
        };
        let line = format!("{} {}  {}", mark, ui::dim(&c.label()), c.meta.title);
        if c.id == cur {
            println!("  {}  {}", line, ui::yellow("← you are here"));
        } else {
            println!("  {}", line);
        }
    }
    let done = all.iter().filter(|c| p.is_done(c.id)).count();
    println!(
        "\n  {} of {} complete.  {}",
        done,
        all.len(),
        ui::dim("`learnyoutla print` to start · `learnyoutla help` for all commands")
    );
    Ok(true)
}

fn show(ch: &Challenge, total: usize) -> CmdResult {
    let (dir, created) = scaffold(ch)?;
    println!("{}\n", header(ch, total));
    print!("{}", ui::render_markdown(ch.readme()));
    println!();
    println!("{}", ui::dim(&"─".repeat(46)));
    for f in &created {
        println!("  {} {}", ui::green("created"), f);
    }
    let main_file = dir.join(ch.learner_files().into_iter().next().unwrap_or_default());
    println!("  {}  {}", ui::bold("Edit:"), util::pretty_path(&main_file));
    println!("  {}  learnyoutla verify", ui::bold("Then:"));
    println!("  {} learnyoutla hint", ui::bold("Stuck?"));
    Ok(true)
}

fn cmd_print() -> CmdResult {
    let all = challenges::all();
    let p = Progress::load();
    show(current(&all, &p), all.len())
}

fn cmd_select(key: &str) -> CmdResult {
    let all = challenges::all();
    let ch = challenges::find(&all, key)
        .ok_or_else(|| format!("no challenge matches `{}`. Run `learnyoutla` to see the list.", key))?;
    let mut p = Progress::load();
    p.current = Some(ch.id.to_string());
    p.save()?;
    show(ch, all.len())
}

fn cmd_next() -> CmdResult {
    let all = challenges::all();
    let mut p = Progress::load();
    let cur = current(&all, &p).number;
    let next = all
        .iter()
        .find(|c| c.number > cur && !p.is_done(c.id))
        .or_else(|| all.iter().find(|c| !p.is_done(c.id)));
    match next {
        Some(ch) => {
            p.current = Some(ch.id.to_string());
            p.save()?;
            show(ch, all.len())
        }
        None => {
            println!(
                "{}",
                ui::green("You've completed every challenge. You know TLA+ now. Go find a bug in a real system!")
            );
            Ok(true)
        }
    }
}

fn cmd_verify(explicit: Option<PathBuf>) -> CmdResult {
    let all = challenges::all();
    let mut p = Progress::load();
    let ch = current(&all, &p);
    let dir = learner_dir(ch, explicit)?;
    let tools = tlc::tools()?;

    println!("{}", header(ch, all.len()));
    println!("{}\n", ui::dim(&format!("Verifying {} …", util::pretty_path(&dir))));
    let graded = grade::grade(ch, &dir, &tools)?;
    print_report(&graded);

    if graded.passed() {
        p.mark_done(ch.id);
        p.current = Some(ch.id.to_string());
        p.save()?;
        println!();
        println!("{}", ui::bold(&ui::green("# PASS  Your spec is correct!")));
        println!(
            "\n  Compare with the reference solution: {}",
            ui::bold("learnyoutla solution")
        );
        if all.iter().any(|c| !p.is_done(c.id)) {
            println!("  On to the next challenge:           {}", ui::bold("learnyoutla next"));
        } else {
            println!(
                "\n  {}",
                ui::bold(&ui::magenta("That was the last one. You've finished learnyoutla!"))
            );
        }
        Ok(true)
    } else {
        println!();
        println!("{}", ui::bold(&ui::red("# FAIL  Not quite yet.")));
        println!(
            "\n  Fix the issues above and run {} again. Stuck? {}",
            ui::bold("learnyoutla verify"),
            ui::bold("learnyoutla hint")
        );
        Ok(false)
    }
}

fn print_report(g: &Graded) {
    match g {
        Graded::Fatal(msg) => {
            let mut lines = msg.lines();
            println!("  {} {}", ui::red(ui::FAIL), lines.next().unwrap_or(""));
            for l in lines.take(40) {
                println!("    {}", l);
            }
        }
        Graded::Report(results) => {
            for r in results {
                let mark = if r.passed { ui::green(ui::PASS) } else { ui::red(ui::FAIL) };
                println!("  {} {}", mark, r.label);
                for d in &r.detail {
                    for l in d.lines() {
                        if l.starts_with("hint: ") {
                            println!("      {}", ui::yellow(l));
                        } else {
                            println!("      {}", ui::dim(l));
                        }
                    }
                }
            }
            let passed = results.iter().filter(|r| r.passed).count();
            println!("\n  {} of {} checks passed", passed, results.len());
        }
    }
}

fn cmd_run(args: &[String]) -> CmdResult {
    let (ours, extra): (&[String], &[String]) = match args.iter().position(|a| a == "--") {
        Some(i) => (&args[..i], &args[i + 1..]),
        None => (args, &[]),
    };
    let all = challenges::all();
    let p = Progress::load();
    let ch = current(&all, &p);
    let (dir, module) = target_module(ch, ours.first().map(PathBuf::from))?;
    let module = &module;
    let file = dir.join(format!("{}.tla", module));
    if !file.exists() {
        return Err(format!(
            "{} doesn't exist yet. Run `learnyoutla print` first.",
            util::pretty_path(&file)
        ));
    }
    let tools = tlc::tools()?;

    // TLC looks for the config next to the spec, so run on a copy of the
    // learner's .tla/.cfg files. If there's no Module.cfg, use an empty one
    // (enough to evaluate ASSUME statements in constant modules).
    let tmp = util::TempDir::new()?;
    let entries = std::fs::read_dir(&dir).map_err(|e| format!("can't read {}: {}", dir.display(), e))?;
    for entry in entries.flatten() {
        let p = entry.path();
        let ext = p.extension().and_then(|e| e.to_str()).unwrap_or("");
        if p.is_file() && (ext == "tla" || ext == "cfg") {
            std::fs::copy(&p, tmp.path().join(entry.file_name()))
                .map_err(|e| format!("couldn't copy {}: {}", p.display(), e))?;
        }
    }
    let tla_name = format!("{}.tla", module);
    let src = std::fs::read_to_string(tmp.path().join(&tla_name)).unwrap_or_default();
    if tlc::has_pluscal(&src) {
        if let Err(why) = tlc::translate_pluscal(&tools, tmp.path(), &tla_name)? {
            return Err(format!("the PlusCal translator couldn't translate {}:\n{}", tla_name, why));
        }
        eprintln!(
            "{}",
            ui::dim("(translated your PlusCal first; `learnyoutla translate` writes the translation into your file)")
        );
    }
    let cfg_name = format!("{}.cfg", module);
    if !dir.join(&cfg_name).exists() {
        util::write_file(&tmp.path().join(&cfg_name), "")?;
        eprintln!(
            "{}",
            ui::dim(&format!("(no {} found, so running with an empty config)", cfg_name))
        );
    }
    let ok = tlc::run_interactive(
        &tools,
        &tlc::TlcRun {
            dir: tmp.path(),
            module,
            cfg: Path::new(&cfg_name),
            check_deadlock: true,
            timeout: Duration::from_secs(0),
        },
        Path::new(&format!("{}.tla", module)),
        extra,
    )?;
    Ok(ok)
}

/// `learnyoutla translate`: run the PlusCal translator on the learner's own
/// file, so they can read the TLA+ it produces.
fn cmd_translate(explicit: Option<PathBuf>) -> CmdResult {
    let all = challenges::all();
    let p = Progress::load();
    let ch = current(&all, &p);
    let (dir, module) = target_module(ch, explicit)?;
    let name = format!("{}.tla", module);
    let file = dir.join(&name);
    let src = std::fs::read_to_string(&file)
        .map_err(|_| format!("{} doesn't exist yet. Run `learnyoutla print` first.", util::pretty_path(&file)))?;
    if !tlc::has_pluscal(&src) {
        return Err(format!(
            "{} has no PlusCal algorithm in it (look for `(*--algorithm`).",
            util::pretty_path(&file)
        ));
    }
    let tools = tlc::tools()?;
    match tlc::translate_pluscal(&tools, &dir, &name)? {
        Ok(()) => {
            println!(
                "  {} Translated. The TLA+ is between the BEGIN TRANSLATION and END TRANSLATION lines in {}.",
                ui::green(ui::PASS),
                util::pretty_path(&file)
            );
            println!(
                "{}",
                ui::dim("    Edit the algorithm, not the translation: it's regenerated every time.")
            );
            Ok(true)
        }
        Err(why) => {
            println!("  {} The PlusCal translator couldn't translate {}:", ui::red(ui::FAIL), name);
            for l in why.lines() {
                println!("    {}", l);
            }
            Ok(false)
        }
    }
}

fn cmd_hint() -> CmdResult {
    let all = challenges::all();
    let mut p = Progress::load();
    let ch = current(&all, &p);
    let hints = ch.hints();
    if hints.is_empty() {
        println!("This challenge has no hints. Sorry!");
        return Ok(true);
    }
    let shown = p.hints.get(ch.id).copied().unwrap_or(0);
    let upto = (shown + 1).min(hints.len());
    println!("{}\n", header(ch, all.len()));
    for (i, h) in hints.iter().take(upto).enumerate() {
        println!("{}", ui::bold(&ui::yellow(&format!("Hint {} of {}", i + 1, hints.len()))));
        print!("{}", ui::render_markdown(h));
        println!();
    }
    if upto < hints.len() {
        println!("{}", ui::dim("Run `learnyoutla hint` again for a more specific hint."));
    } else {
        println!(
            "{}",
            ui::dim("That's every hint. If you're still stuck, `learnyoutla solution --force` shows the answer.")
        );
    }
    p.hints.insert(ch.id.to_string(), upto);
    p.save()?;
    Ok(true)
}

fn cmd_solution(force: bool) -> CmdResult {
    let all = challenges::all();
    let p = Progress::load();
    let ch = current(&all, &p);
    if !p.is_done(ch.id) && !force {
        println!(
            "You haven't passed {} yet. Give it another go, or try `learnyoutla hint`.\n{}",
            ui::bold(&ch.meta.title),
            ui::dim("(If you really want to see it now: `learnyoutla solution --force`.)")
        );
        return Ok(false);
    }
    println!("{}\n", header(ch, all.len()));
    println!("{}\n", ui::bold("Reference solution"));
    for (name, content) in ch.solution_files() {
        println!("{}", ui::bold(&ui::cyan(&format!("── {} ", name))));
        for l in content.lines() {
            println!("  {}", l);
        }
        println!();
    }
    println!(
        "{}",
        ui::dim("There's usually more than one good answer. If yours passed, it's correct.")
    );
    Ok(true)
}

fn cmd_reset(yes: bool) -> CmdResult {
    if !yes {
        print!("Forget all learnyoutla progress? Your spec files are not touched. [y/N] ");
        let _ = std::io::stdout().flush();
        let mut line = String::new();
        let _ = std::io::stdin().read_line(&mut line);
        if !line.trim().eq_ignore_ascii_case("y") {
            println!("Nothing changed.");
            return Ok(true);
        }
    }
    Progress::default().save()?;
    println!("Progress reset. Run `learnyoutla` to start again.");
    Ok(true)
}

fn cmd_doctor() -> CmdResult {
    let mut ok = true;
    let good = |s: String| println!("  {} {}", ui::green(ui::PASS), s);
    let bad = |s: String| println!("  {} {}", ui::red(ui::FAIL), s);

    println!("{}\n", ui::bold("learnyoutla doctor"));
    good(format!("learnyoutla {}", env!("CARGO_PKG_VERSION")));
    good(format!("data folder: {}", tlc::home_dir().display()));

    match tlc::find_java() {
        Ok(j) if j.major >= tlc::MIN_JAVA => {
            good(format!("Java {} ({})", j.version, j.path.display()))
        }
        Ok(j) => {
            ok = false;
            bad(format!(
                "Java {} is too old; TLC needs Java {}+ ({})",
                j.version,
                tlc::MIN_JAVA,
                j.path.display()
            ));
        }
        Err(e) => {
            ok = false;
            bad(e);
        }
    }

    match tlc::jar_state() {
        tlc::JarState::Ready(p) => good(format!(
            "TLA+ tools v{} (checksum ok): {}",
            tlc::TLA_TOOLS_VERSION,
            p.display()
        )),
        tlc::JarState::Override(p) if p.exists() => good(format!(
            "TLA+ tools from LEARNYOUTLA_JAR (not checksum-verified): {}",
            p.display()
        )),
        tlc::JarState::Override(p) => {
            ok = false;
            bad(format!("LEARNYOUTLA_JAR points at {}, which doesn't exist", p.display()));
        }
        tlc::JarState::Missing(p) | tlc::JarState::Corrupt(p, _) => match tlc::download_jar(&p) {
            Ok(()) => good(format!("TLA+ tools v{} downloaded: {}", tlc::TLA_TOOLS_VERSION, p.display())),
            Err(e) => {
                ok = false;
                bad(e);
            }
        },
    }

    if ok {
        match smoke_test() {
            Ok(n) => good(format!("TLC runs: checked a tiny spec ({} states)", n)),
            Err(e) => {
                ok = false;
                bad(format!("TLC smoke test failed: {}", e));
            }
        }
    }

    println!();
    if ok {
        println!("{}", ui::green("All good. Run `learnyoutla` to begin."));
    } else {
        println!("{}", ui::red("Fix the problems above, then run `learnyoutla doctor` again."));
    }
    Ok(ok)
}

fn smoke_test() -> Result<u64, String> {
    let tools = tlc::tools()?;
    let tmp = util::TempDir::new()?;
    util::write_file(
        &tmp.path().join("Smoke.tla"),
        "---- MODULE Smoke ----\nEXTENDS Naturals\nVARIABLE x\nInit == x = 0\nNext == x' = (x + 1) % 3\n====\n",
    )?;
    let cfg = tmp.path().join("Smoke.cfg");
    util::write_file(&cfg, "INIT Init\nNEXT Next\n")?;
    let raw = tlc::run_captured(
        &tools,
        &tlc::TlcRun {
            dir: tmp.path(),
            module: "Smoke",
            cfg: &cfg,
            check_deadlock: true,
            timeout: Duration::from_secs(60),
        },
    )?;
    match tlc::parse(&raw.text).outcome(raw.timed_out) {
        tlc::Outcome::Ok { distinct } => Ok(distinct.unwrap_or(0)),
        o => Err(grade::describe_outcome(&o).join("\n")),
    }
}

/// `learnyoutla dev check [name]`: for course authors. Every reference
/// solution must pass, and every starter must fail.
fn cmd_dev(args: &[String]) -> CmdResult {
    match args.first().map(|s| s.as_str()) {
        Some("check") => {}
        _ => return Err("usage: learnyoutla dev check [challenge]".into()),
    }
    let all = challenges::all();
    let selected: Vec<&Challenge> = match args.get(1) {
        Some(k) => vec![challenges::find(&all, k).ok_or_else(|| format!("no challenge `{}`", k))?],
        None => all.iter().collect(),
    };
    let tools = tlc::tools()?;
    let mut ok = true;
    for ch in selected {
        let mut problems = Vec::new();
        for (kind, files, should_pass) in [
            ("solution", ch.solution_files(), true),
            ("starter", ch.starter_files(), false),
        ] {
            let tmp = util::TempDir::new()?;
            for (name, content) in files {
                util::write_file(&tmp.path().join(name), content)?;
            }
            let g = grade::grade(ch, tmp.path(), &tools)?;
            if g.passed() != should_pass {
                problems.push(format!(
                    "{} should {} but {}",
                    kind,
                    if should_pass { "pass" } else { "fail" },
                    if should_pass { "failed:" } else { "passed" }
                ));
                if should_pass {
                    print_report(&g);
                }
            }
        }
        if problems.is_empty() {
            println!("  {} {} {}", ui::green(ui::PASS), ch.label(), ch.id);
        } else {
            ok = false;
            println!("  {} {} {}", ui::red(ui::FAIL), ch.label(), ch.id);
            for pr in problems {
                println!("      {}", pr);
            }
        }
    }
    Ok(ok)
}
