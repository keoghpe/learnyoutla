# Nondeterminism: let TLC solve a puzzle

Your traffic lights could only ever do one thing at a time, so
each state had one possible next state. Real systems aren't like that.
Messages can arrive in any order, any process can run next, and any user can
click any button. A spec captures this with **nondeterminism**: from one
state there can be many possible next states, and TLC explores **all** of
them.

## Where nondeterminism comes from

**Disjunction.** If `Next == A \/ B` and both `A` and `B` are possible,
either can happen:

```
Next == \/ x' = x + 1
        \/ x' = x * 2
```

**Existential quantifiers.** `\E` in an action means "for some choice of
value, this step happens", so each choice is a possible next state:

```
Roll == \E n \in 1..6 : die' = n          \* six possible next states
Send == \E m \in Messages : inbox' = inbox \cup {m}
```

This is the main way to say "any process could do this" or "any message
could arrive". You'll use it constantly from now on.

## Making TLC search for you

TLC does a **breadth-first** search: it finds every state reachable in 1
step, then in 2 steps, and so on. So when an invariant fails, the trace it
prints is a **shortest** route to the failure.

That's handy beyond finding bugs. If you want to know whether some state is
reachable, write an invariant that says it **isn't**, and let TLC try to
break it. If TLC finds a counterexample, the trace is the shortest way to get
there.

## The puzzle

In *Die Hard with a Vengeance*, the heroes must put **exactly 4 gallons** of
water on a scale to disarm a bomb. They have a fountain, a 3-gallon jug and a
5-gallon jug, and nothing else. The jugs have no markings.

At each step you can:

- fill either jug to the top from the fountain,
- empty either jug onto the ground, or
- pour one jug into the other until the first is empty or the second is
  full, whichever comes first.

## Your task

`Jugs.tla` declares `small` (gallons in the 3-gallon jug) and `big`
(gallons in the 5-gallon jug). Define:

1. `TypeOK`: `small` is between 0 and 3, and `big` is between 0 and 5.
2. `Init`: both jugs start empty.
3. The six actions `FillSmall`, `FillBig`, `EmptySmall`, `EmptyBig`,
   `SmallToBig` and `BigToSmall`. For the pours, work out how much water
   actually moves. A `Min(a, b)` helper and a `LET` help.
4. `Next` and `Spec`.
5. `NotSolved`: the invariant "the big jug doesn't hold exactly 4 gallons".

Then add `INVARIANT NotSolved` to `Jugs.cfg` and run `learnyoutla run`.
TLC "breaks" your invariant, and the error trace it prints is the solution
to the puzzle.

`verify` checks that your jugs follow the rules, that `TypeOK` holds, and
that TLC can solve the puzzle with your spec.

## Background

Puzzles about measuring water with unmarked jugs are centuries old. This one
became a TLA+ classic through Leslie Lamport's TLA+ Video Course
(https://lamport.azurewebsites.net/video/videos.html), which also uses the
trick of breaking an invariant to make TLC find the answer. His `DieHard.tla`
is in https://github.com/tlaplus/Examples.
