# Temporal properties

Every property you've checked so far has been an **invariant**: a statement
about each state on its own. Some of the most important properties can't be
said that way:

- "every request **eventually** gets a response"
- "the leader election **eventually** finishes"
- "the light turns red **again and again**"

These are about whole behaviors, so you need **temporal logic**: the "TL" in
TLA+.

## Safety and liveness

There are two kinds of property:

- **Safety**: something bad never happens. "Two processes are never both in
  the critical section." If it's violated, there's a specific moment where
  it went wrong, and a finite trace shows it.
- **Liveness**: something good eventually happens. "Every request is
  eventually answered." No finite trace can violate it, because the good
  thing might still be about to happen. A counterexample is an **infinite**
  behavior where it never does. TLC shows these as a trace that ends in a
  loop, or in stuttering forever.

## The operators

For formulas `P` and `Q` (true or false in each state):

| You write | Read it as                          | Holds for a behavior when …                  |
|-----------|-------------------------------------|-----------------------------------------------|
| `[]P`     | always P                            | P is true in every state                      |
| `<>P`     | eventually P                        | P is true in at least one state               |
| `[]<>P`   | always eventually P, i.e. infinitely often | no matter how far you go, P is true again later |
| `<>[]P`   | eventually always P                 | from some point on, P is true forever         |
| `P ~> Q`  | P leads to Q                        | whenever P is true, Q is true then or later   |

`P ~> Q` means `[](P => <>Q)`. It's the usual way to write "every request
is eventually answered": `Requested ~> Answered`.

You've already used `[]` on an **action**: `[][Next]_vars` says every step
is a `Next` step or a stuttering step. The same form states a safety
property about steps:

```
[][count' >= count]_count      \* count never goes down
```

## Checking temporal properties

List them in the config under `PROPERTY` instead of `INVARIANT`. They're
checked against a `SPECIFICATION`, which must be a temporal formula like
`Spec`:

```
SPECIFICATION Spec
PROPERTY EventuallyDone
```

There's a catch. `Init /\ [][Next]_vars` allows a behavior that stutters
forever and does nothing, and that violates every "eventually". The specs in
this challenge add **fairness**, `/\ WF_vars(Change)`, which rules that out:
if the light can change, it eventually does. Fairness is the next challenge.
For now, just know that it's there.

## Your task

A pedestrian crossing has a light (`"red"`, `"green"` or `"yellow"`) and
a button. Pressing the button sets `button` to `TRUE`, and the crossing
clears it again when it serves the pedestrian. In `LightProps.tla`, define:

1. `AlwaysValid`: always, `light` is one of the three colors and `button` is
   a boolean (`BOOLEAN` is the set `{TRUE, FALSE}`).
2. `EventuallyGreen`: the light is green at some point.
3. `InfinitelyOftenRed`: the light is red infinitely often.
4. `ButtonServed`: whenever the button is pressed, it's eventually cleared.
5. `NoGreenToRed`: the light never goes straight from green to red. This is a
   property of **steps**, so write it as `[][...]_light`.

As in the mutual exclusion challenge, `verify` runs your properties against
a correct light and several broken ones, and each broken light must be caught
by the property it breaks.
