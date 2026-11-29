---- MODULE LYT_TCommit ----
\* The abstract transaction commit problem: what any commit protocol must do,
\* with no messages or managers. RMs prepare, then all commit or all abort.
CONSTANT RM
VARIABLE rmState
TCInit == rmState = [r \in RM |-> "working"]
CanCommit == \A r \in RM : rmState[r] \in {"prepared", "committed"}
NotCommitted == \A r \in RM : rmState[r] # "committed"
Prepare(r) == rmState[r] = "working" /\ rmState' = [rmState EXCEPT ![r] = "prepared"]
Decide(r) == \/ rmState[r] = "prepared" /\ CanCommit /\ rmState' = [rmState EXCEPT ![r] = "committed"]
             \/ rmState[r] \in {"working", "prepared"} /\ NotCommitted
                /\ rmState' = [rmState EXCEPT ![r] = "aborted"]
TCNext == \E r \in RM : Prepare(r) \/ Decide(r)
TCSpec == TCInit /\ [][TCNext]_rmState
====
