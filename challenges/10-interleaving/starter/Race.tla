---- MODULE Race ----
EXTENDS Naturals, FiniteSets

CONSTANT Procs

VARIABLES x, pc, tmp, lock

vars == <<x, pc, tmp, lock>>

TypeOK == TRUE

Init == FALSE

Read(p) == FALSE

Write(p) == FALSE

Finished == FALSE

RacyNext == (\E p \in Procs : Read(p) \/ Write(p)) \/ Finished

RacySpec == Init /\ [][RacyNext]_vars

LockedRead(p) == FALSE

LockedWrite(p) == FALSE

LockedNext == FALSE

LockedSpec == Init /\ [][LockedNext]_vars

Correct == TRUE

====
