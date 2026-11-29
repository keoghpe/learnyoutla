---- MODULE LYT_BothGreen ----
\* Broken: a light may go green whenever it's red.
VARIABLES ns, ew, turn
Init == ns = "red" /\ ew = "red" /\ turn = "ns"
Cycle(c) == CASE c = "red" -> "green" [] c = "green" -> "yellow" [] OTHER -> "red"
Next == \/ ns' = Cycle(ns) /\ ew' = ew /\ turn' = turn
        \/ ew' = Cycle(ew) /\ ns' = ns /\ turn' = turn
L == INSTANCE Traffic
TypeOK == L!TypeOK
Safe == L!Safe
====
