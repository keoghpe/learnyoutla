---- MODULE LYT_SelfishPeterson ----
\* Peterson's algorithm for two processes. Broken: each process gives the turn to itself.
CONSTANT Procs
VARIABLES pc, stage, flag, turn
Other(p) == CHOOSE q \in Procs : q # p
Init == /\ pc = [p \in Procs |-> "idle"] /\ stage = [p \in Procs |-> "none"]
        /\ flag = [p \in Procs |-> FALSE] /\ turn = CHOOSE p \in Procs : TRUE
Request(p) == pc[p] = "idle" /\ pc' = [pc EXCEPT ![p] = "waiting"] /\ stage' = [stage EXCEPT ![p] = "flag"]
              /\ UNCHANGED <<flag, turn>>
SetFlag(p) == stage[p] = "flag" /\ flag' = [flag EXCEPT ![p] = TRUE] /\ stage' = [stage EXCEPT ![p] = "turn"]
              /\ UNCHANGED <<pc, turn>>
SetTurn(p) == stage[p] = "turn" /\ turn' = p /\ stage' = [stage EXCEPT ![p] = "wait"]
              /\ UNCHANGED <<pc, flag>>
Enter(p) == stage[p] = "wait" /\ (~flag[Other(p)] \/ turn = p)
            /\ pc' = [pc EXCEPT ![p] = "cs"] /\ stage' = [stage EXCEPT ![p] = "none"] /\ UNCHANGED <<flag, turn>>
Exit(p) == pc[p] = "cs" /\ pc' = [pc EXCEPT ![p] = "idle"] /\ flag' = [flag EXCEPT ![p] = FALSE]
           /\ UNCHANGED <<stage, turn>>
Next == \E p \in Procs : Request(p) \/ SetFlag(p) \/ SetTurn(p) \/ Enter(p) \/ Exit(p)
P == INSTANCE MutexProps
TypeOK == P!TypeOK
MutualExclusion == P!MutualExclusion
====
