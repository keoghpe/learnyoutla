---- MODULE LYT_YellowGreen ----
\* Broken: east-west may go green while north-south is still yellow.
VARIABLES ns, ew, turn
Init == ns = "red" /\ ew = "red" /\ turn = "ns"
Next == \/ ns = "red" /\ ew = "red" /\ ns' = "green" /\ ew' = ew /\ turn' = "ew"
        \/ ns = "green" /\ ns' = "yellow" /\ ew' = ew /\ turn' = turn
        \/ ns = "yellow" /\ ew = "red" /\ ew' = "green" /\ ns' = ns /\ turn' = "ns"
        \/ ns = "yellow" /\ ns' = "red" /\ ew' = ew /\ turn' = turn
        \/ ew = "green" /\ ew' = "yellow" /\ ns' = ns /\ turn' = turn
        \/ ew = "yellow" /\ ew' = "red" /\ ns' = ns /\ turn' = turn
L == INSTANCE Traffic
TypeOK == L!TypeOK
Safe == L!Safe
====
