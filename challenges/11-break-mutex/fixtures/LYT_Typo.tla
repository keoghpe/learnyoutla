---- MODULE LYT_Typo ----
\* Broken: a process enters a state called "critical" instead of "cs". It never
\* breaks mutual exclusion, because nobody is ever in "cs"!
CONSTANT Procs
VARIABLES pc, holder
Init == pc = [p \in Procs |-> "idle"] /\ holder = "nobody"
Request(p) == pc[p] = "idle" /\ pc' = [pc EXCEPT ![p] = "waiting"] /\ UNCHANGED holder
Enter(p) == pc[p] = "waiting" /\ holder = "nobody" /\ pc' = [pc EXCEPT ![p] = "critical"] /\ holder' = p
Exit(p) == pc[p] = "critical" /\ pc' = [pc EXCEPT ![p] = "idle"] /\ holder' = "nobody"
Next == \E p \in Procs : Request(p) \/ Enter(p) \/ Exit(p)
P == INSTANCE MutexProps
TypeOK == P!TypeOK
MutualExclusion == P!MutualExclusion
====
