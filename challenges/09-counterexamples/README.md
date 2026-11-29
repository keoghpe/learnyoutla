# Reading counterexamples

When TLC finds a problem it prints an **error trace**. Most of your time with
TLA+ is spent reading these traces, so this challenge is practice at it. You
won't write a spec this time. You'll fix one.

## Anatomy of a trace

Here's a trace from a spec where two people share a bank account:

```
Error: Invariant NoOverdraft is violated.
Error: The behavior up to this point is:
State 1: <Initial predicate>
/\ balance = 10
/\ pc = [alice |-> "check", bob |-> "check"]

State 2: <Check line 14, col 10 to line 17, col 32 of module Bank>
/\ balance = 10
/\ pc = [alice |-> "withdraw", bob |-> "check"]
...
```

- The first line says **what** went wrong: which invariant failed, or that
  there was a deadlock.
- Each state is numbered. The text in angle brackets is the **action** that
  produced it, with its location in your spec, so you know which definition
  to look at.
- Under each state is the value of every variable. A record or function
  prints as `[alice |-> ..., bob |-> ...]` or `(1 :> ... @@ 2 :> ...)`.
- The **last** state is the bad one. Everything before it is the shortest
  route TLC found to get there.

A good way to read a trace is to start at the last state, ask "why is this
bad?", and then walk backwards to find the step where things went wrong.

`learnyoutla verify` shows traces in a compact form. `learnyoutla run`
shows TLC's full output, like the example above.

## Deadlock

TLC also reports a **deadlock** when it reaches a state where `Next` allows
no step at all. Sometimes that's a real bug: two processes are each waiting
for the other. Sometimes the system has simply finished. If finishing is
fine, say so in the spec with an action that allows stuttering once the work
is done:

```
Done == /\ AllFinished
        /\ UNCHANGED vars
```

Be precise with its guard. An action that can **always** stutter hides
every deadlock, including real ones.

## Your task

`Buffer.tla` describes a producer and a consumer that share a
first-in-first-out buffer. It has two invariants:

- `Bounded`: the buffer never holds more than `Capacity` items.
- `FIFO`: items come out in the order they went in, and none go missing.

The spec has **three** problems. Run `learnyoutla run`, read the trace, and
fix the problem it points at. Then run it again for the next one.

Fix the **actions**, not the invariants: they're correct. Don't remove any
behavior the producer and consumer should have, either. `verify` checks that
your buffer can still do everything a correct buffer can, and that it hasn't
gained a `Done` step that can happen too early.
