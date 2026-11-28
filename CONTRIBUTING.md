# Contributing

## Building

```bash
cargo build
cargo test                       # unit tests, plus every challenge (needs Java and the jar)
./target/debug/learnyoutla dev check      # every solution passes, every starter fails
./target/debug/learnyoutla dev check 03   # just one challenge
```

The minimum supported Rust version is 1.80. `Cargo.lock` is committed with
dependency versions that build on it. `cargo build` and `cargo test` use the
lock file automatically, but `cargo install` only does with `--locked`.

Before running `cargo update`, check that the result still builds on 1.80.
Cargo 1.80 doesn't choose versions to match `rust-version`.

To try the CLI without touching your own progress, point it at a scratch home:

```bash
LEARNYOUTLA_HOME=/tmp/lyt LEARNYOUTLA_JAR=~/.learnyoutla/tools/tla2tools-1.7.4.jar ./target/debug/learnyoutla
```

Set `LEARNYOUTLA_KEEP_TMP=1` to keep the generated grading folders so you can
run TLC on them by hand.

## Adding a challenge

Each challenge is a folder in `challenges/`, and folders are ordered by name:

```
challenges/04-functions/
  challenge.toml     metadata and checks
  README.md          the lesson and the task
  hints.md           2-3 hints, separated by lines containing only ---
  starter/Funcs.tla  what the learner starts with (must parse, must fail the checks)
  solution/Funcs.tla the reference solution (must pass)
  fixtures/          optional hidden files used by model checks
```

Everything is embedded into the binary at build time.

### challenge.toml

```toml
title = "Functions and records"
part = "Part 1 · The math"
module = "Funcs"              # learner edits Funcs.tla
# files = ["Funcs.tla", "Funcs.cfg"]   # optional; defaults to [<module>.tla]

# Expression checks: evaluated against the learner's module.
[[expr]]
expr = "Double(21)"
equals = "42"
message = "Shown when this check fails."  # optional

[[expr]]
holds = "\\A n \\in 0..10 : Double(n) = n + n"   # must evaluate to TRUE

# Model checks: run TLC and compare the outcome.
[[model]]
name = "Your clock never goes past 12"
spec = "Clock"                # module to check; defaults to `module`; may be a fixture
cfg = """
INIT Init
NEXT Next
INVARIANT InRange
"""
expect = "ok"                 # ok | invariant:<Name> | deadlock | temporal | violation
states = 12                   # optional: exact distinct state count (with "ok")
check_deadlock = true         # optional, default true
timeout_secs = 120            # optional
message = "..."               # optional
```

### Break-the-spec challenges

Put a correct spec and some buggy variants in `fixtures/`. Have each one
`INSTANCE` the learner's property module and expose the learner's invariant,
then add one `[[model]]` per fixture: `expect = "ok"` for the correct spec and
`expect = "invariant:Inv"` for each buggy one.

### Writing style

- Teach one idea per challenge, and show an example before asking for it.
- Write for programmers who have never seen the math. Introduce every symbol
  (with its ASCII spelling) before using it.
- Hints get more specific each time. The last one should nearly give it away
  without being the answer.
- Give a failing check a `message` when the reason isn't obvious, for
  example a vacuous-truth case.
