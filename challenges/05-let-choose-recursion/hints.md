`Max(S)` is "the m in S such that every x in S is at most m". That's one
`CHOOSE` with a `\A` inside: `CHOOSE m \in S : \A x \in S : x <= m`.
`Min` flips the comparison.

`ISqrt(n)` is a `CHOOSE` over `0..n` with two conditions: `k * k <= n` and
`(k + 1) * (k + 1) > n`.

---

`Sum` is the `Count` example from the lesson, adding `x` instead of 1.
Don't forget `RECURSIVE Sum(_)` before it.

`Factorial[n \in Nat] == IF n = 0 THEN 1 ELSE n * Factorial[n - 1]`

`SeqSum(s)` is `IF s = <<>> THEN 0 ELSE Head(s) + SeqSum(Tail(s))`, and it
needs its own `RECURSIVE` declaration.

---

`Fib(n) == IF n < 2 THEN n ELSE Fib(n - 1) + Fib(n - 2)`

`SortedSeq(S)`: if `S` is empty, the answer is `<<>>`. Otherwise
`LET m == Min(S) IN <<m>> \o SortedSeq(S \ {m})`.
