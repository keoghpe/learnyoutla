---- MODULE LYT_LivelockLock ----
\* Broken: raise your flag; if the other flag is up, politely lower yours and
\* try again. Both processes can keep backing off forever.
CONSTANT Procs
VARIABLES pc, flag
vars == <<pc, flag>>
Other(p) == CHOOSE q \in Procs : q # p
Init == pc = [p \in Procs |-> "idle"] /\ flag = [p \in Procs |-> FALSE]
Go(p, from, to) == pc[p] = from /\ pc' = [pc EXCEPT ![p] = to]
Request(p) == Go(p, "idle", "flag") /\ UNCHANGED flag
SetFlag(p) == Go(p, "flag", "check") /\ flag' = [flag EXCEPT ![p] = TRUE]
Enter(p) == Go(p, "check", "cs") /\ ~flag[Other(p)] /\ UNCHANGED flag
BackOff(p) == Go(p, "check", "flag") /\ flag[Other(p)] /\ flag' = [flag EXCEPT ![p] = FALSE]
Exit(p) == Go(p, "cs", "idle") /\ flag' = [flag EXCEPT ![p] = FALSE]
Next == \E p \in Procs : Request(p) \/ SetFlag(p) \/ Enter(p) \/ BackOff(p) \/ Exit(p)
Spec == Init /\ [][Next]_vars /\ \A p \in Procs : WF_vars(SetFlag(p) \/ Enter(p) \/ BackOff(p) \/ Exit(p))
P == INSTANCE LiveProps
SomeoneEnters == P!SomeoneEnters
EveryoneEnters == P!EveryoneEnters
====
