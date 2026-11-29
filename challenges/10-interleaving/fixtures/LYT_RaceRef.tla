---- MODULE LYT_RaceRef ----
EXTENDS Naturals, FiniteSets
CONSTANT Procs
VARIABLES x, pc, tmp, lock
vars == <<x, pc, tmp, lock>>
Init == x = 0 /\ pc = [p \in Procs |-> "read"] /\ tmp = [p \in Procs |-> 0] /\ lock = "none"
Rd(p) == pc[p] = "read" /\ tmp' = [tmp EXCEPT ![p] = x] /\ pc' = [pc EXCEPT ![p] = "write"] /\ x' = x
Wr(p) == pc[p] = "write" /\ x' = tmp[p] + 1 /\ pc' = [pc EXCEPT ![p] = "done"] /\ tmp' = tmp
Racy == \E p \in Procs : (Rd(p) \/ Wr(p)) /\ lock' = lock
Locked == \E p \in Procs : \/ Rd(p) /\ lock = "none" /\ lock' = p
                           \/ Wr(p) /\ lock' = "none"
RacySpec == Init /\ [][Racy]_vars
LockedSpec == Init /\ [][Locked]_vars

L == INSTANCE Race
LearnerRacy == L!RacySpec
LearnerLocked == L!LockedSpec
LearnerTypeOK == L!TypeOK
====
