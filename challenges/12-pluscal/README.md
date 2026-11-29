# PlusCal: algorithms that translate to TLA+

Writing `pc[p] = "read" /\ pc' = [pc EXCEPT ![p] = "write"]` by hand
gets old fast. **PlusCal** is an algorithm language that looks like
pseudocode and **translates** into an ordinary TLA+ spec, with `pc`, `Init`,
`Next` and `Spec` all written for you. It's how most engineers write their
first real specs.

## The shape of a PlusCal algorithm

A PlusCal algorithm lives inside a **comment** in a TLA+ module, so the
TLA+ parser ignores it:

```
---- MODULE Countdown ----
EXTENDS Naturals, TLC

(*--algorithm countdown
variables n = 3;
begin
  Loop:
    while n > 0 do
      n := n - 1;
    end while;
  Finish:
    assert n = 0;
end algorithm; *)

====
```

The building blocks are:

| PlusCal                           | Meaning                                   |
|-----------------------------------|-------------------------------------------|
| `variables x = 0, y \in 1..3;`    | declare variables with initial values      |
| `x := e;`                         | assignment                                |
| `if c then ... else ... end if;`  | conditional                               |
| `while c do ... end while;`       | loop                                      |
| `assert c;`                       | stop with an error if `c` is false (needs `EXTENDS TLC`) |
| `skip;`                           | do nothing                                |
| `Name:`                           | a **label**                               |

`y \in 1..3` in a `variables` declaration means the initial value can be
**any** of them, so TLC checks every one. That's nondeterminism in PlusCal.

### Labels

Every statement belongs to the label above it, and **everything under one
label happens in one atomic step**. There are a few rules: the first
statement needs a label, every `while` needs a label, and you'll get an error
from the translator if a label is missing where one's required. You'll learn
much more about labels in the next challenge.

You can't call a label `Done`, because PlusCal uses `"Done"` for "finished".

## Translating

Run:

```
learnyoutla translate
```

This writes the TLA+ translation into your file between two marker lines,
`\* BEGIN TRANSLATION` and `\* END TRANSLATION`. Open the file and read it.
You'll recognize everything:

- `VARIABLES` lists your variables plus **`pc`**, the program counter.
  Its value is the label that runs next, or `"Done"` when the algorithm is
  finished.
- Each label becomes an **action** with the same name, guarded by
  `pc = "Loop"` (for example).
- `Next` is the disjunction of the labels, and `Spec` is
  `Init /\ [][Next]_vars`.

**Edit the algorithm, never the translation.** The translation is
regenerated every time. `verify` and `run` translate a copy of your file
automatically, so you only need `translate` when you want to read the
output. In TLC's traces, line numbers for actions refer to the translated
file.

Definitions that use `pc` or the variables must go **after** the
translation, because that's where the variables are declared. Definitions
the algorithm uses (like `GCD`) go **before** the algorithm.

## Your task

Euclid's algorithm computes the greatest common divisor (GCD) of two
positive numbers: while they're different, subtract the smaller from the
larger. When they're equal, that's the GCD. `Euclid.tla` has the skeleton.

1. Define `GCD(a, b)` in TLA+, using the math from Part 1: the largest number
   that divides both `a` and `b`. `Divides` is already there.
2. Replace the `skip` with Euclid's loop, working on `u` and `v`. Keep the
   labels `Loop` and `Check`.
3. Translate it, then define `PartialCorrectness` **after the translation**:
   if the algorithm has finished, `u` is the GCD of `x` and `y`.

The `assert` and `PartialCorrectness` say the same thing in two ways: one
inside the algorithm and one as an invariant you can check from outside.
"Partial" means it promises the answer is right **if** the algorithm
finishes. Proving that it does finish needs the liveness tools from Part 4.

`verify` checks your algorithm on every `x` and `y` from 1 to 6.
