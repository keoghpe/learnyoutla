# Your first behavior

Part 1 was about values that never change. Now you'll describe a **system**:
something with a state that changes over time.

## States and behaviors

A **state** is an assignment of values to the spec's **variables**. A
**behavior** is a sequence of states: one possible history of the system.
A TLA+ spec is a description of every behavior the system is allowed to have.

You describe those behaviors with two formulas:

- **`Init`** says what the first state can be.
- **`Next`** says how one state may change into the next.

## Actions and primes

`Next` is an **action**: a formula that relates the current state to the
next one. Unprimed variables (`x`) mean the value **now**, and primed
variables (`x'`, typed with an apostrophe) mean the value in the **next**
state.

```
VARIABLE x

Init == x = 0
Next == x' = x + 1
```

`x' = x + 1` isn't an assignment. It's a true-or-false statement about a pair
of states, and it's true exactly when the new `x` is one more than the old
`x`. Since it's just a formula, it can do anything a formula can do, such as
have conditions:

```
Up   == x < 5 /\ x' = x + 1     \* only possible when x < 5
Down == x > 0 /\ x' = x - 1
Next == Up \/ Down              \* each step is an Up step or a Down step
```

A condition like `x < 5` that only mentions the current state is called a
**guard**. If it's false, that action can't happen.

### UNCHANGED

An action must say what happens to **every** variable. If it leaves some
alone, say so with `UNCHANGED`:

```
UNCHANGED y              \* the same as y' = y
UNCHANGED <<y, z>>       \* y' = y /\ z' = z
```

If you forget, the variable can take **any** value in the next state.
TLC will complain that it doesn't know what the variable's value is.

## The whole spec

By convention the complete specification is called `Spec`:

```
vars == <<x, y>>
Spec == Init /\ [][Next]_vars
```

`[][Next]_vars` reads "always, every step is a `Next` step, or a step where
`vars` don't change". You'll learn what `[]` means in Part 4. For now,
copy this line into every spec.

Steps where nothing changes are called **stuttering** steps, and they're
always allowed. They're how a spec leaves room for parts of the world it
doesn't describe.

## Running TLC on a behavior

The starter folder contains `Clock.cfg`, a **config file** that tells TLC
which formulas are `Init` and `Next`:

```
INIT Init
NEXT Next
```

Run `learnyoutla run` to have TLC explore every reachable state and print
how many it found.

## Your task

Model a 12-hour wall clock with an alarm switch. `Clock.tla` declares
three variables:

- `hour`: a number from 1 to 12
- `period`: the string `"AM"` or `"PM"`
- `alarm`: `TRUE` when the alarm is on

Define:

1. `Init`: the clock starts at **12 AM** (midnight) with the alarm **off**.
2. `Tick`: the hour advances by one, from 12 back to 1. The period flips
   (AM to PM, or PM to AM) when the hour goes from **11 to 12**, just like a
   real clock. Ticking doesn't change the alarm.
3. `Toggle`: the alarm switches on if it was off, or off if it was on. The
   time doesn't change.
4. `Next`: a step is a `Tick` or a `Toggle`.
5. `Spec`: the usual `Init /\ [][Next]_vars`.

`verify` checks that your clock has exactly the states it should, that
every step it takes follows the rules above, and that it can take every
step the rules allow.

## Background

The clock is adapted from `HourClock`, the first example in Leslie Lamport's
book *Specifying Systems* (free online: https://lamport.azurewebsites.net/tla/book.html).
