Each action is a guard plus the changes plus `UNCHANGED` for the rest:

```
NSYellow == /\ ns = "green"
            /\ ns' = "yellow"
            /\ UNCHANGED <<ew, turn>>
```

`TypeOK` is three conjuncts with `\in`, for example
`ns \in {"green", "yellow", "red"}`.

---

`NSGreen` has three conditions and changes two variables:

```
NSGreen == /\ ns = "red" /\ ew = "red" /\ turn = "ns"
           /\ ns' = "green"
           /\ turn' = "ew"
           /\ UNCHANGED ew
```

`Next` is the disjunction of all six actions.

---

"At least one light is red" is `ns = "red" \/ ew = "red"`.

Writing "they aren't both green" isn't enough. A yellow light and a green
light at the same time is also a crash waiting to happen.

TLC should find 6 reachable states.
