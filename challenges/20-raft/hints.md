The properties, in the style of the earlier challenges:

```
ElectionSafety == \A a, b \in Servers :
    (role[a] = "leader" /\ role[b] = "leader" /\ currentTerm[a] = currentTerm[b]) => a = b

CommittedAgree == \A e1, e2 \in committed : e1[1] = e2[1] => e1[2] = e2[2]
```

For `LogMatching`, quantify over two servers and an index
`i \in 1..MaxLogLen`. If `i` is within both logs and the entries there are
equal, then `SubSeq(log[a], 1, i) = SubSeq(log[b], 1, i)`.

---

`LogOk(c, v)` compares last terms first, then lengths:

```
LogOk(c, v) == \/ LastTerm(log[c]) > LastTerm(log[v])
               \/ /\ LastTerm(log[c]) = LastTerm(log[v])
                  /\ Len(log[c]) >= Len(log[v])
```

The consistency check: the entries before `i` must match. Because of how
TLC evaluates actions, write it with `IF` rather than `\/`, so `log[f][0]`
is never evaluated:

```
/\ IF i = 1 THEN TRUE ELSE log[f][i - 1] = log[l][i - 1]
```

---

The commit rule is the subtle one, the "Figure 8" problem from the Raft
paper. An entry from an **earlier** term can be on a majority and still be
overwritten later, by a leader that never had it. Raft's fix: a leader only
commits entries from its **own** term by counting replicas. Earlier entries
are then committed along with them. Add this to `Commit`:

```
/\ log[l][i] = currentTerm[l]
```
