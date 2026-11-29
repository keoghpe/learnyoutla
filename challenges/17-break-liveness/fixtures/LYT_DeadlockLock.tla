---- MODULE LYT_DeadlockLock ----
\* Broken: raise your flag, then wait for the other flag to go down. If both
\* processes raise their flags, both wait forever.
CONSTANT Procs
VARIABLES pc, flag
vars == <<pc, flag>>
Other(p) == CHOOSE q \in Procs : q # p
Init == pc = [p \in Procs |-> "idle"] /\ flag = [p \in Procs |-> FALSE]
Go(p, from, to) == pc[p] = from /\ pc' = [pc EXCEPT ![p] = to]
Request(p) == Go(p, "idle", "flag") /\ UNCHANGED flag
SetFlag(p) == Go(p, "flag", "wait") /\ flag' = [flag EXCEPT ![p] = TRUE]
Enter(p) == Go(p, "wait", "cs") /\ ~flag[Other(p)] /\ UNCHANGED flag
Exit(p) == Go(p, "cs", "idle") /\ flag' = [flag EXCEPT ![p] = FALSE]
Next == \E p \in Procs : Request(p) \/ SetFlag(p) \/ Enter(p) \/ Exit(p)
Spec == Init /\ [][Next]_vars /\ \A p \in Procs : WF_vars(SetFlag(p) \/ Enter(p) \/ Exit(p))
P == INSTANCE LiveProps
SomeoneEnters == P!SomeoneEnters
EveryoneEnters == P!EveryoneEnters
====
