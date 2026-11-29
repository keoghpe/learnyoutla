# Fairness

`Init /\ [][Next]_vars` says what a system **may** do. It never says the
system **must** do anything. Doing nothing forever (stuttering) is always
allowed, so no liveness property can hold. That's deliberate: a spec
shouldn't promise progress unless you decide it should.

**Fairness** is how you decide. It's an extra conjunct on the spec that
rules out behaviors where an action is unfairly ignored.

## Weak fairness

```
WF_vars(A)
```

**Weak fairness** of `A`: if `A` is **continuously** enabled (possible in
every state from some point on), then an `A` step eventually happens. In
other words, an action can't be possible forever and yet never happen.

This is the right assumption for most processes: "if a process is ready to
run and stays ready, the scheduler eventually runs it".

## Strong fairness

```
SF_vars(A)
```

**Strong fairness** of `A`: if `A` is enabled **infinitely often**, even if
it keeps getting disabled in between, then an `A` step eventually happens.

Strong fairness is a stronger promise, and real systems don't always give it.
You need it when an action is only possible on and off, such as a process
that needs a lock that's sometimes free and sometimes taken.

## Which actions should be fair?

Put fairness on the actions that the real system really does guarantee will
happen. Don't just make everything fair. Saying `WF_vars(Next)` is a strong
claim, and it can hide liveness bugs by assuming away the behaviors that
cause them.

A spec with fairness looks like this:

```
FairSpec == /\ Init
            /\ [][Next]_vars
            /\ WF_vars(Send)
            /\ SF_vars(Receive)
```

TLC can check liveness properties against a spec like this. (Fairness only
affects which **infinite** behaviors are allowed. It never changes which
states are reachable, so it can't fix a safety bug.)

In PlusCal, write `fair process` for a weakly fair process, `fair+ process`
for a strongly fair one, or `--fair algorithm` to make every process weakly
fair.

## Your task

`Fair.tla` has two processes sharing a lock. Process `a` takes it and gives
it back, over and over, forever. Process `b` needs it just once.

1. `BFinishes`: `b` eventually finishes (`bDone` becomes `TRUE`).
2. `ALetsGo`: whenever `a` holds the lock, it eventually doesn't.
3. `WeakSpec`: `Spec`, plus **weak** fairness on each of the four actions.
   `verify` checks that this makes `a` let go, but that `b` can still starve.
   Look at the trace TLC gives for `BFinishes`, and work out why.
4. `StrongSpec`: `Spec`, with the fairness that guarantees **both**
   properties. Use strong fairness only where weak fairness isn't enough.
