`TypeOK` is a single function-set membership: `pc \in [Procs -> ...]`.

---

"No two different processes" means quantifying over pairs:
`\A p, q \in Procs : ...`. Don't forget that `p` and `q` can be the same
process. You need `p # q`, or every process would conflict with itself.

---

```
MutualExclusion == \A p, q \in Procs :
                     (p # q) => ~(pc[p] = "cs" /\ pc[q] = "cs")
```

If the 3-process check fails, make sure you didn't refer to specific
processes such as `p1`, or count only two of them.
