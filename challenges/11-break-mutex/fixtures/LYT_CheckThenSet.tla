---- MODULE LYT_CheckThenSet ----
\* Broken: check the other flag, then (in a separate step) raise your own.
CONSTANT Procs
VARIABLES pc, stage, flag
Other(p) == CHOOSE q \in Procs : q # p
Init == pc = [p \in Procs |-> "idle"] /\ stage = [p \in Procs |-> "none"] /\ flag = [p \in Procs |-> FALSE]
Request(p) == pc[p] = "idle" /\ pc' = [pc EXCEPT ![p] = "waiting"] /\ stage' = [stage EXCEPT ![p] = "check"]
              /\ UNCHANGED flag
Check(p) == stage[p] = "check" /\ ~flag[Other(p)] /\ stage' = [stage EXCEPT ![p] = "set"] /\ UNCHANGED <<pc, flag>>
SetAndEnter(p) == stage[p] = "set" /\ flag' = [flag EXCEPT ![p] = TRUE] /\ pc' = [pc EXCEPT ![p] = "cs"]
                  /\ stage' = [stage EXCEPT ![p] = "none"]
Exit(p) == pc[p] = "cs" /\ pc' = [pc EXCEPT ![p] = "idle"] /\ flag' = [flag EXCEPT ![p] = FALSE] /\ UNCHANGED stage
Next == \E p \in Procs : Request(p) \/ Check(p) \/ SetAndEnter(p) \/ Exit(p)
P == INSTANCE MutexProps
TypeOK == P!TypeOK
MutualExclusion == P!MutualExclusion
====
