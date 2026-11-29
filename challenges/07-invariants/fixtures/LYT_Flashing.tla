---- MODULE LYT_Flashing ----
\* Broken: a red light can start "flashing", which isn't a color we allow.
VARIABLES ns, ew, turn
Init == ns = "red" /\ ew = "red" /\ turn = "ns"
Next == \/ ns = "red" /\ ns' = "flashing" /\ ew' = ew /\ turn' = turn
        \/ ns = "flashing" /\ ns' = "red" /\ ew' = ew /\ turn' = turn
L == INSTANCE Traffic
TypeOK == L!TypeOK
Safe == L!Safe
====
