---- MODULE LYT_TestAndSet ----
\* An atomic test-and-set lock, for any number of processes. Correct.
CONSTANT Procs
VARIABLES pc, locked
Init == pc = [p \in Procs |-> "idle"] /\ locked = FALSE
Request(p) == pc[p] = "idle" /\ pc' = [pc EXCEPT ![p] = "waiting"] /\ UNCHANGED locked
Enter(p) == pc[p] = "waiting" /\ ~locked /\ locked' = TRUE /\ pc' = [pc EXCEPT ![p] = "cs"]
Exit(p) == pc[p] = "cs" /\ pc' = [pc EXCEPT ![p] = "idle"] /\ locked' = FALSE
Next == \E p \in Procs : Request(p) \/ Enter(p) \/ Exit(p)
P == INSTANCE MutexProps
TypeOK == P!TypeOK
MutualExclusion == P!MutualExclusion
====
