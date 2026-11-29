`TypeOK` uses function sets:

```
TypeOK == /\ x \in Nat
          /\ pc \in [Procs -> {"read", "write", "done"}]
          /\ tmp \in [Procs -> Nat]
          /\ lock \in Procs \cup {"none"}
```

`Write(p)` is the mirror of `Read(p)` from the lesson, plus
`UNCHANGED <<tmp, lock>>`. Remember that `Read` must leave `lock` alone too.

---

`Finished == (\A p \in Procs : pc[p] = "done") /\ UNCHANGED vars`

`Correct` is an implication:
`(\A p \in Procs : pc[p] = "done") => x = Cardinality(Procs)`. You'll need
`FiniteSets` in your `EXTENDS`.

---

`LockedRead(p)` is `Read(p)`'s three conditions, plus `lock = "none"` and
`lock' = p`, with only `x` unchanged. `LockedWrite(p)` is `Write(p)` with
`lock' = "none"` and only `tmp` unchanged.

Expect 13 states for `RacyNext` and 9 for `LockedNext` with two
processes.
