# Break the spec: mutual exclusion

So far you've written specs and TLC has checked them against invariants.
This time it's the other way round. **You** write the properties, and
`verify` runs them against a collection of locks, some correct and some
broken. Your properties must catch every broken lock and pass every correct
one.

This is a real skill. A property that's too weak lets bugs through, and one
that's too strict reports bugs that aren't there. Either way, you stop
trusting it.

## The problem

Several processes share a resource, such as a file or a printer, that only
one of them may use at a time. The code that uses it is the **critical
section**. A **lock** (or "mutual exclusion algorithm") is the protocol
processes follow to enter and leave it.

Every lock you'll be tested against has a variable `pc` that says where each
process is:

- `"idle"`: doing something else
- `"waiting"`: trying to get in (running the lock's entry protocol)
- `"cs"`: in the critical section

The locks have other variables too, such as flags and turn counters, but
your properties only need `pc`.

## How your properties reach the locks

`MutexProps.tla` declares `CONSTANT Procs` and `VARIABLE pc`, and nothing
else. Each lock is a separate module with its own `pc`. It imports your
definitions with an `INSTANCE` statement:

```
P == INSTANCE MutexProps
MutualExclusion == P!MutualExclusion
```

`INSTANCE` brings in another module's definitions, with its constants and
variables replaced by the ones of the same name in the importing module. So
your `pc` becomes the lock's `pc`. You'll use `INSTANCE` yourself in the
capstone.

## Your task

In `MutexProps.tla`, define:

1. `TypeOK`: every process's `pc` is `"idle"`, `"waiting"` or `"cs"`.
2. `MutualExclusion`: no two **different** processes are in the critical
   section at the same time.

They're short. The work is in making them exactly right: `verify` includes
locks for 2 and 3 processes, so don't assume there are only two.

## Background

Peterson's algorithm was published by Gary L. Peterson in 1981, in
*Myths About the Mutual Exclusion Problem*. It's one of the most studied
algorithms in concurrency, and a favorite first target for model checkers.
