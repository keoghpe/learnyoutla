# Invariants and TypeOK

TLC explored every state of your clock, but it wasn't **checking** anything.
This challenge adds the thing that makes model checking worth doing: an
**invariant**.

## Invariants

An invariant is a formula about a single state that should be true in
**every** reachable state. You list invariants in the config file:

```
INIT Init
NEXT Next
INVARIANT TypeOK
INVARIANT Safe
```

TLC then checks each one in every state it reaches. If one is false, TLC
stops and prints the shortest behavior that gets there: an **error trace**,
or **counterexample**. That's how TLA+ finds bugs: you state what must
never go wrong, and TLC searches for a way it can.

## TypeOK

TLA+ has no types. A variable can hold a number in one state and a set in
the next, and nothing will stop you. So almost every spec starts with an
invariant, conventionally called `TypeOK`, that says what values each
variable should have:

```
TypeOK == /\ x \in 0..10
          /\ owner \in Procs \cup {"nobody"}
          /\ balance \in [Accounts -> Nat]
```

`TypeOK` catches typos and confused actions early, and it documents the
spec for whoever reads it next.

## Your task

Model the traffic lights at a crossroads. One light faces north-south and
the other faces east-west. `Traffic.tla` declares three variables:

- `ns` and `ew`: each is `"green"`, `"yellow"` or `"red"`
- `turn`: `"ns"` or `"ew"`, the direction that's allowed to go green next

The rules are:

- Initially both lights are red and it's north-south's turn.
- `NSGreen`: if **both** lights are red and it's `"ns"`'s turn, `ns` turns
  green and the turn passes to `"ew"`.
- `NSYellow`: a green `ns` turns yellow.
- `NSRed`: a yellow `ns` turns red.
- `EWGreen`, `EWYellow`, `EWRed`: the same for `ew`. So `EWGreen` needs both
  lights red and `turn = "ew"`, and passes the turn back to `"ns"`.

Define:

1. `Init`, the six actions, `Next`, and `Spec`.
2. `TypeOK`: every variable has one of the values listed above.
3. `Safe`: the safety property for a crossroads. At every moment, **at
   least one light is red**. (A yellow light still lets cars through.)

The starter `Traffic.cfg` already lists both invariants, so
`learnyoutla run` checks them.

`verify` checks your spec against the rules and counts its states. It also
runs your `TypeOK` and `Safe` against some broken traffic lights, to make
sure they catch what they should.
