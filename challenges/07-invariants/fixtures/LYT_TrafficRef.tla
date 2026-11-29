---- MODULE LYT_TrafficRef ----
VARIABLES ns, ew, turn
vars == <<ns, ew, turn>>
Init == ns = "red" /\ ew = "red" /\ turn = "ns"
Go(me, other, t, next) == me = "red" /\ other = "red" /\ turn = t /\ me' = "green" /\ turn' = next
NSGreen == Go(ns, ew, "ns", "ew") /\ ew' = ew
EWGreen == Go(ew, ns, "ew", "ns") /\ ns' = ns
NSYellow == ns = "green" /\ ns' = "yellow" /\ ew' = ew /\ turn' = turn
NSRed == ns = "yellow" /\ ns' = "red" /\ ew' = ew /\ turn' = turn
EWYellow == ew = "green" /\ ew' = "yellow" /\ ns' = ns /\ turn' = turn
EWRed == ew = "yellow" /\ ew' = "red" /\ ns' = ns /\ turn' = turn
Next == NSGreen \/ NSYellow \/ NSRed \/ EWGreen \/ EWYellow \/ EWRed
Spec == Init /\ [][Next]_vars

L == INSTANCE Traffic
LearnerSpec == L!Spec
TypeOK == L!TypeOK
Safe == L!Safe
====
