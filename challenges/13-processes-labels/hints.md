The loop in `Counter.tla`:

```
Loop:
  while i < Iters do
    Read:
      tmp := x;
    Write:
      x := tmp + 1;
      i := i + 1;
  end while;
```

`AtomicCounter.tla` is the same, with the two inner labels merged into one,
`Incr:`, and no `tmp`.

---

`pc` is a function now, so "every worker is done" is
`\A p \in 1..N : pc[p] = "Done"`, and
`Correct == (\A p \in 1..N : pc[p] = "Done") => x = N * Iters`.

---

For `MinFinal`, add to `Counter.tla`:

```
AllDone == \A p \in 1..N : pc[p] = "Done"
AtLeast3 == AllDone => x >= 3
```

and set `N = 2`, `Iters = 3` and `INVARIANT AtLeast3` in `Counter.cfg`. TLC
breaks it, and the trace shows how. Try `x >= 2` next. The surprising answer
comes from one worker reading early and writing late, wiping out the other
worker's progress, twice.
