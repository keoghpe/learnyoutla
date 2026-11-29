---- MODULE LYT_TwoAtATime ----
\* Broken: a counter that lets up to two processes in at once.
EXTENDS Naturals
CONSTANT Procs
VARIABLES pc, inside
Init == pc = [p \in Procs |-> "idle"] /\ inside = 0
Request(p) == pc[p] = "idle" /\ pc' = [pc EXCEPT ![p] = "waiting"] /\ UNCHANGED inside
Enter(p) == pc[p] = "waiting" /\ inside < 2 /\ inside' = inside + 1 /\ pc' = [pc EXCEPT ![p] = "cs"]
Exit(p) == pc[p] = "cs" /\ pc' = [pc EXCEPT ![p] = "idle"] /\ inside' = inside - 1
Next == \E p \in Procs : Request(p) \/ Enter(p) \/ Exit(p)
P == INSTANCE MutexProps
TypeOK == P!TypeOK
MutualExclusion == P!MutualExclusion
====
