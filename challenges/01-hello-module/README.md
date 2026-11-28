# Hello, module

TLA+ is a language for describing systems precisely enough that a computer
can check them. You describe what states a system can be in and how it may
move between them, then the **TLC model checker** explores every possible
behavior looking for bugs.

Before any of that, you need the language TLA+ is written in, which is
ordinary mathematics. The first five challenges teach that math. There's no
"state" yet, just definitions, like a tiny functional programming language.

## Modules

Every TLA+ file is a **module**. The file `Hello.tla` must contain a module
named `Hello`:

```
---- MODULE Hello ----
EXTENDS Naturals

\* definitions go here

====
```

- The `----` line opens the module. At least four dashes on each side.
- The `====` line closes it. Anything after it is ignored.
- `EXTENDS Naturals` imports the natural numbers: `+`, `-`, `*`, `<`, `..` and friends.
- `\*` starts a line comment. `(* like this *)` is a block comment.

## Definitions

You define things with `==` (read "is defined to be"):

```
Answer == 42
Triple(n) == n * 3
Average(a, b) == (a + b) \div 2
```

`Answer` is a constant. `Triple` is an **operator** with one parameter.
There's no `return`: the right-hand side *is* the value.

Order matters: you can only use a name **below** the line where it's defined.
TLA+ has no forward references, so recursion needs special syntax, which you'll
meet in challenge 5.

A few things will trip up programmers:

- `==` defines. `=` tests equality. `x = 3` is a boolean, not an assignment.
- "Not equal" is `#` (or `/=`).
- Integer division is `\div` and remainder is `%`. With Naturals there are
  no negative numbers and no fractions, so `/` doesn't exist.
- Booleans are `TRUE` and `FALSE`. Strings are `"in double quotes"`.
- `IF cond THEN a ELSE b` is an expression, like a ternary.

```
Abs(n) == IF n < 0 THEN -n ELSE n     \* (needs Integers, not Naturals)
IsZero(n) == n = 0                    \* a boolean-valued operator
```

## Your task

Open `Hello.tla` and replace each placeholder definition:

1. `Answer` equals `42`.
2. `Double(n)` is twice `n`.
3. `Square(n)` is `n` times itself.
4. `IsEven(n)` is `TRUE` when `n` is even and `FALSE` otherwise.
5. `Max(a, b)` is the larger of `a` and `b`.
6. `Greeting` is the string `"Hello, TLA+!"`.

## Trying things out

To see what an expression evaluates to, add `TLC` to your EXTENDS line
(`EXTENDS Naturals, TLC`) and put this at the bottom of the module, just above
the `====`:

```
ASSUME PrintT(Double(5))
```

then run `learnyoutla run`. TLC prints `10`. `ASSUME` states something that
must be true, and `PrintT` prints its argument and returns `TRUE`, which
makes it a handy debugging trick. Delete these lines when you're done.

When you think you've got it, run `learnyoutla verify`.
