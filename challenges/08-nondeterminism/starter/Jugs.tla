---- MODULE Jugs ----
EXTENDS Naturals

VARIABLES small, big

vars == <<small, big>>

TypeOK == TRUE

Init == FALSE

\* Define FillSmall, FillBig, EmptySmall, EmptyBig, SmallToBig and BigToSmall.

Next == FALSE

Spec == Init /\ [][Next]_vars

NotSolved == TRUE

====
