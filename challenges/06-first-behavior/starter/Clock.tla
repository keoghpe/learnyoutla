---- MODULE Clock ----
EXTENDS Naturals

VARIABLES hour, period, alarm

vars == <<hour, period, alarm>>

Init == FALSE   \* replace FALSE with your initial state

Tick == FALSE

Toggle == FALSE

Next == FALSE

Spec == Init /\ [][Next]_vars

====
