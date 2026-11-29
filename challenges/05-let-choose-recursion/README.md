# LET, CHOOSE and recursion

This is the last challenge in the math part. It gives you three tools for
writing bigger definitions.

## LET: local definitions

`LET ... IN` names a value inside one expression, so you don't repeat it:

```
Hypotenuse2(a, b) ==
    LET aa == a * a
        bb == b * b
    IN  aa + bb
```

The names after `LET` only exist inside that expression. They can take
arguments too: `LET Twice(x) == 2 * x IN Twice(3)`.

## CHOOSE: pick something

`CHOOSE x \in S : P(x)` is **some** element of `S` that satisfies `P`:

```
CHOOSE n \in 1..10 : n * n = 49         \* 7
CHOOSE x \in {"a", "b"} : TRUE          \* either "a" or "b"; you don't get to know which
```

There are two things to know about `CHOOSE`:

- It's **deterministic**. The same `CHOOSE` always gives the same answer.
  It isn't random, and it doesn't mean "try every possibility". (You'll meet
  real nondeterminism in Part 2.)
- If nothing in `S` satisfies `P`, the value is unspecified, and TLC
  reports an error. Only use `CHOOSE` when you know something exists.

`CHOOSE` is ideal for things like "the largest element": describe the
property you want, and let TLA+ find it.

## Recursion

Operators can call themselves if you declare them `RECURSIVE` before the
definition. The declaration uses one `_` per argument:

```
RECURSIVE Count(_)
Count(S) == IF S = {} THEN 0
            ELSE LET x == CHOOSE x \in S : TRUE
                 IN  1 + Count(S \ {x})
```

That's the standard way to walk a set: pick any element, handle it, and
recurse on the rest.

You can also define recursive **functions**, with no declaration needed:

```
Triangle[n \in Nat] == IF n = 0 THEN 0 ELSE n + Triangle[n - 1]
```

`Triangle[4]` is 10. Note the square brackets. TLC only evaluates the
entries you actually use, so a domain of `Nat` is fine here.

Make sure every recursion has a base case it eventually reaches. If it
doesn't, TLC will run out of stack or time.

## Your task

Open `Recursion.tla` and define:

1. `Max(S)`: the largest number in a nonempty set `S`. Use `CHOOSE`.
2. `Min(S)`: the smallest.
3. `ISqrt(n)`: the integer square root of `n`, the largest `k` with
   `k * k <= n`. So `ISqrt(10) = 3`.
4. `Sum(S)`: the sum of a set of numbers. The sum of `{}` is 0.
5. `Factorial`: a recursive **function** on `Nat`, with `Factorial[0] = 1`.
6. `SeqSum(s)`: the sum of a sequence of numbers (sequences can repeat
   values, sets can't). Use `Head` and `Tail`.
7. `Fib(n)`: the Fibonacci numbers, with `Fib(0) = 0`, `Fib(1) = 1`, and
   each later one the sum of the two before it.
8. `SortedSeq(S)`: the elements of a set of numbers as a sequence in
   increasing order, so `SortedSeq({3, 1, 2}) = <<1, 2, 3>>`. Use your `Min`.

Then run `learnyoutla verify`.
