# Logic and quantifiers

Specs are full of statements like "**every** server agrees on the leader" or
"**some** message is still in flight". In TLA+ these are written with logic.

## Connectives

| You write   | Meaning                        | Math |
|-------------|--------------------------------|------|
| `A /\ B`    | A and B                        | ∧    |
| `A \/ B`    | A or B                         | ∨    |
| `~A`        | not A                          | ¬    |
| `A => B`    | A implies B (if A then B)      | ⇒    |
| `A <=> B`   | A if and only if B             | ⇔    |

`A => B` is only false when A is true and B is false. "If it's raining,
the ground is wet" isn't broken on a sunny day.

### Bulleted lists

Long conjunctions and disjunctions are usually written as **bulleted lists**,
one condition per line:

```
CanVote(age, registered) ==
    /\ age >= 18
    /\ registered
```

The indentation matters: every bullet in a list must start in the same
column. You'll see this style in almost every real spec.

## Quantifiers

**For all** (`\A`) and **there exists** (`\E`) range over a set:

```
\A x \in S : x > 0          \* every element of S is positive
\E x \in S : x % 2 = 0      \* at least one element of S is even
\E a, b \in S : a + b = 10  \* some two elements (possibly the same one!) sum to 10
```

Over the empty set, `\A` is always `TRUE` (there's nothing to disprove it)
and `\E` is always `FALSE` (there's nothing to find). This is called
**vacuous truth**, and it shows up in real specs all the time.

> TLC can only check quantifiers over finite sets. `\E k \in Nat : ...`
> is valid math, but TLC can't enumerate every natural number.
> Use a bounded range such as `0..n` instead.

## Your task

Open `Logic.tla` and define:

1. `AllPositive(S)`: every element of `S` is greater than 0.
2. `HasEven(S)`: some element of `S` is even.
3. `Divides(d, n)`: `d` divides `n` exactly, meaning there's some `k` with
   `d * k = n`. Use a quantifier over a bounded range, not `%`.
4. `IsPrime(n)`: `n` is greater than 1, and no number from 2 to `n - 1`
   divides it. Use your `Divides`.
5. `Primes(S)`: the elements of `S` that are prime.
6. `IsMax(m, S)`: `m` is in `S`, and no element of `S` is bigger than `m`.
7. `PairSumsTo(S, t)`: two **different** elements of `S` add up to `t`.
8. `Xor(p, q)`: exactly one of the booleans `p` and `q` is `TRUE`.

Then run `learnyoutla verify`.
