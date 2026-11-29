```
BFinishes == <>bDone
ALetsGo == (holder = "a") ~> (holder # "a")
```

`WeakSpec` is `Spec` with four more conjuncts:
`WF_vars(AcquireA)`, `WF_vars(ReleaseA)`, `WF_vars(AcquireB)` and
`WF_vars(ReleaseB)`.

---

In the trace for `WeakSpec`, `a` takes and releases the lock forever.
`AcquireB` is enabled every time the lock is free, but not **continuously**,
because `a` keeps taking it. Weak fairness doesn't force it. Strong fairness
does.

---

`b` also needs the lock to keep becoming free, and to let go once it's done.
So:

```
StrongSpec == /\ Spec
              /\ WF_vars(ReleaseA)
              /\ SF_vars(AcquireB)
              /\ WF_vars(ReleaseB)
```
