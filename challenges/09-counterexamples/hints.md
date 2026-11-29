The first trace TLC shows you breaks `FIFO` after two `Put` steps. Look at
`buf` and `produced` in the last state. Is the newest item at the front of
the buffer or the back? Which end does `Get` take from?

---

Once items go in at the back (`Append(buf, item)`), the next trace breaks
`Bounded`. Count the `Put` steps: the buffer ends up with 3 items, but
`Capacity` is 2. Look at the guard in `Put` that's supposed to prevent
that. Is it `<=` or `<`?

---

The last problem is a deadlock after every item has been produced and
consumed. Nothing is wrong, the system has finished, so add an action that
allows stuttering only then, and add it to `Next`:

```
Done == /\ Len(consumed) = MaxItems
        /\ UNCHANGED vars
```
