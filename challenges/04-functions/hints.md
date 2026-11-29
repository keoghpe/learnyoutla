`SquareFn(S)` is a single `[n \in S |-> ...]`. `Range(f)` is a set map
over the domain: `{f[x] : x \in DOMAIN f}`. `Increment` is one `EXCEPT`
with `@ + 1`.

---

`IsInjective(f)` says: for all `a, b` in `DOMAIN f`, if `f[a] = f[b]` then
`a = b`. `Injections(S, T)` filters `[S -> T]` with it.

For records, `Birthday` is `[p EXCEPT !.age = @ + 1]`, and `Adults` and
`Names` are the filter and map you know from the Sets challenge.

---

`Swap(t)` is `<<t[2], t[1]>>`.

For `Reverse(s)`, position 1 gets the last element, `s[Len(s)]`, and
position `i` gets `s[Len(s) - i + 1]`. So
`Reverse(s) == [i \in 1..Len(s) |-> s[Len(s) - i + 1]]`. It works for the
empty sequence too, because `1..0` is the empty set.
