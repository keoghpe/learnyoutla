# Processes, labels and atomicity

In the interleaving challenge you wrote `pc`, `Read(p)` and `Write(p)` by
hand to find a lost update. In PlusCal the same model is a few lines long,
and the question "what happens in one step?" becomes a question of where
you put the **labels**.

## Processes

A `process` block describes code that runs in many copies at once:

```
(*--algorithm example
variables x = 0;                \* global: shared by every process

process worker \in 1..N         \* one copy for each element of 1..N
variables tmp = 0;              \* local: each copy has its own
begin
  Step:
    tmp := x;
end process;

end algorithm; *)
```

Inside a process, `self` is the ID of the copy that's running (here, a number
from 1 to N). When translated:

- local variables become **functions** from process IDs to values (`tmp[1]`,
  `tmp[2]`, …), and so does `pc`,
- each label becomes an action with a `self` parameter, like `Step(self)`,
- `Next` is "some process takes a step": `\E self \in 1..N : worker(self)`.

That's exactly the pattern you wrote by hand. You can have several `process`
blocks, for example a `producer` and a `consumer`, as long as their IDs are
different.

## Labels are atomicity

Everything under one label happens in **one step**, and no other process can
run in the middle of it. Between labels, any other process can run. So
labels are how you say what the hardware or the system really guarantees:

```
Read:   tmp := x;          \* two steps: another process can
Write:  x := tmp + 1;      \* change x between them

Incr:   x := x + 1;        \* one step: nothing can interrupt it
```

Too few labels and your spec assumes more atomicity than the real system
has, so it can miss bugs. Too many and the state space grows for no reason.
A good rule of thumb is one label per access to a **shared** variable.

The translator has a few rules about where labels must go:

- the first statement of a process, and every `while`, needs a label,
- one label can't assign to the same variable twice,
- after an `if` or `either` that contains a label, the next statement needs
  a label.

The error messages tell you which rule you broke and where.

## Your task

There are two files this time.

**`Counter.tla`.** `N` workers each add 1 to a shared `x`, `Iters` times,
by reading `x` into `tmp` and then writing `tmp + 1`. Use three labels:
`Loop` on the `while`, `Read` for `tmp := x`, and `Write` for
`x := tmp + 1` together with `i := i + 1`. Then, below the translation:

1. `Correct`: once every worker is `"Done"`, `x = N * Iters`. TLC will show
   that it's violated.
2. `MinFinal`: with `N = 2` and `Iters = 3`, what's the **smallest** final
   value of `x` that TLC can reach? Not 3! Find out by experiment. Write
   invariants of the form "when everyone's done, `x >= k`" and see which
   ones TLC can break, then define `MinFinal` as that number.

**`AtomicCounter.tla`.** The same workers, but each increment is a single
atomic step: two labels, `Loop` and `Incr`. Define `Correct` the same way.
This time it holds.

`learnyoutla run Counter.tla` and `learnyoutla run AtomicCounter.tla` run TLC
on either file, using the `.cfg` file next to it.
