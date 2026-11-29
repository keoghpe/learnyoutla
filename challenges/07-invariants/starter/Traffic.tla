---- MODULE Traffic ----

VARIABLES ns, ew, turn

vars == <<ns, ew, turn>>

Init == FALSE

\* Define NSGreen, NSYellow, NSRed, EWGreen, EWYellow and EWRed here.

Next == FALSE

Spec == Init /\ [][Next]_vars

TypeOK == TRUE

Safe == TRUE

====
