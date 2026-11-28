Most of these are a single operator from the table in the README:
`InBoth` is `\cap`, `OnlyInA` is `\`, `IsSubset` is `\subseteq`, and
`Digits` is a range written with `..`.

---

`Evens` is a **filter** (`{x \in S : condition}`) and `Squares` is a
**map** (`{expression : x \in S}`). For `Size`, add `FiniteSets` to your
EXTENDS line and use `Cardinality`.

---

`SubsetsOfSize` combines two ideas. `SUBSET S` gives you every subset of `S`.
Filter that set, keeping the subsets `T` whose `Cardinality` is `k`:

```
SubsetsOfSize(S, k) == {T \in SUBSET S : ...}
```
