---- MODULE LYT_FairPeterson ----
\* Peterson's algorithm, with weak fairness. Correct: nobody starves.
CONSTANT Procs
VARIABLES pc, flag, turn
vars == <<pc, flag, turn>>
Other(p) == CHOOSE q \in Procs : q # p
Init == pc = [p \in Procs |-> "idle"] /\ flag = [p \in Procs |-> FALSE] /\ turn = CHOOSE p \in Procs : TRUE
Go(p, from, to) == pc[p] = from /\ pc' = [pc EXCEPT ![p] = to]
Request(p) == Go(p, "idle", "flag") /\ UNCHANGED <<flag, turn>>
SetFlag(p) == Go(p, "flag", "turn") /\ flag' = [flag EXCEPT ![p] = TRUE] /\ UNCHANGED turn
SetTurn(p) == Go(p, "turn", "wait") /\ turn' = Other(p) /\ UNCHANGED flag
Enter(p) == Go(p, "wait", "cs") /\ (~flag[Other(p)] \/ turn = p) /\ UNCHANGED <<flag, turn>>
Exit(p) == Go(p, "cs", "idle") /\ flag' = [flag EXCEPT ![p] = FALSE] /\ UNCHANGED turn
Next == \E p \in Procs : Request(p) \/ SetFlag(p) \/ SetTurn(p) \/ Enter(p) \/ Exit(p)
\* Processes may stay idle forever, but once they start, they keep going.
Spec == Init /\ [][Next]_vars /\ \A p \in Procs : WF_vars(SetFlag(p) \/ SetTurn(p) \/ Enter(p) \/ Exit(p))
P == INSTANCE LiveProps
SomeoneEnters == P!SomeoneEnters
EveryoneEnters == P!EveryoneEnters
====
