"Every element" is `\A x \in S : ...` and "some element" is
`\E x \in S : ...`. `AllPositive` and `HasEven` are one quantifier each.

---

For `Divides(d, n)`, search for the multiplier `k` in a finite range:
`\E k \in 0..n : ...`. Then `IsPrime` is a bulleted conjunction:
`n > 1`, and **for all** `d` in `2..(n - 1)`, **not** `Divides(d, n)`.
`Primes` is a set filter like the ones in the Sets challenge.

---

`IsMax` is "`m \in S` and every `x` in `S` is `<= m`".

`PairSumsTo` needs two elements, `\E a, b \in S : ...`, and they must be
different (`a # b`). Otherwise `{2}` would "sum to 4" using 2 twice.

`Xor(p, q)` is true exactly when `p` and `q` differ. There's a one-symbol
answer.
