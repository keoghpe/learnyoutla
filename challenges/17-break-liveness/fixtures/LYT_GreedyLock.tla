---- MODULE LYT_GreedyLock ----
\* Broken (in a subtler way): an atomic test-and-set lock with only weak
\* fairness. Somebody always gets in, but an unlucky process can wait forever.
CONSTANT Procs
VARIABLES pc, locked
vars == <<pc, locked>>
Init == pc = [p \in Procs |-> "idle"] /\ locked = FALSE
Go(p, from, to) == pc[p] = from /\ pc' = [pc EXCEPT ![p] = to]
Request(p) == Go(p, "idle", "waiting") /\ UNCHANGED locked
Enter(p) == Go(p, "waiting", "cs") /\ ~locked /\ locked' = TRUE
Exit(p) == Go(p, "cs", "idle") /\ locked' = FALSE
Next == \E p \in Procs : Request(p) \/ Enter(p) \/ Exit(p)
Spec == Init /\ [][Next]_vars /\ \A p \in Procs : WF_vars(Enter(p) \/ Exit(p))
P == INSTANCE LiveProps
SomeoneEnters == P!SomeoneEnters
EveryoneEnters == P!EveryoneEnters
====
