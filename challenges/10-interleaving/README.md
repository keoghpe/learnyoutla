# Interleaving and race conditions

This is where TLA+ starts to earn its keep. Concurrent code is hard because
the steps of different processes **interleave** in ways nobody thinks to
test. TLC tries every interleaving.

## Many processes in one spec

Give each process its own copy of its local state with a function from the
set of processes:

```
CONSTANT Procs                         \* e.g. {p1, p2}
VARIABLES pc, tmp

Init == /\ pc = [p \in Procs |-> "read"]       \* every process starts at "read"
        /\ tmp = [p \in Procs |-> 0]
```

`pc` stands for **program counter**: where each process is in its code.
Each action takes the process as a parameter, checks where that process is,
and moves it on:

```
Read(p) == /\ pc[p] = "read"
           /\ tmp' = [tmp EXCEPT ![p] = x]
           /\ pc' = [pc EXCEPT ![p] = "write"]
           /\ UNCHANGED x
```

Then `Next` says "**some** process takes a step":

```
Next == \E p \in Procs : Read(p) \/ Write(p)
```

That's the whole trick. Because of `\E`, TLC tries every process at every
step, which covers every possible schedule.

## Constants and model values

`CONSTANT Procs` is a parameter of the spec. The config file gives it a
value:

```
CONSTANT Procs = {p1, p2}
```

`p1` and `p2` aren't defined anywhere. In a config file, an undefined name
like this is a **model value**: a value that's equal to itself and different
from everything else. They're perfect for process IDs and server names.

## Your task

Two processes each want to add 1 to a shared counter `x`. The CPU can't do
that in one step, so each process reads `x` into a local variable `tmp[p]`,
then writes `tmp[p] + 1` back. `Race.tla` declares `x`, `pc`, `tmp` and
`lock`.

Define:

1. `TypeOK`: `x` is a natural number, `pc` maps every process to `"read"`,
   `"write"` or `"done"`, `tmp` maps every process to a natural number, and
   `lock` is a process or the string `"none"`.
2. `Init`: `x` is 0, every process is at `"read"` with `tmp` 0, and
   `lock` is `"none"`.
3. `Read(p)` and `Write(p)`. `Read` copies `x` into `tmp[p]` and moves to
   `"write"`. `Write` sets `x` to `tmp[p] + 1` and moves to `"done"`.
   Neither touches `lock`.
4. `Finished`: every process is `"done"`, and nothing changes. (Otherwise
   TLC reports a deadlock when the work is over.)
5. `RacyNext == (\E p \in Procs : Read(p) \/ Write(p)) \/ Finished`, and
   `RacySpec`.
6. `Correct`: if every process is done, then `x` equals the number of
   processes. (Use `Cardinality`.)

Run TLC on `RacyNext` with the `Correct` invariant. It finds the **lost
update**: both processes read 0, both write 1.

Then fix it with the lock:

7. `LockedRead(p)`: like `Read(p)`, but only when `lock` is `"none"`, and
   it sets `lock` to `p`.
8. `LockedWrite(p)`: like `Write(p)`, but it sets `lock` back to `"none"`.
9. `LockedNext` (with `Finished`) and `LockedSpec`.

`verify` checks that `Correct` catches the race in `RacyNext`, that
`LockedNext` is correct for 2 and 3 processes, and that both versions take
exactly the steps described above.
