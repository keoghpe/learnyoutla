---- MODULE LYT_TPChecks ----
EXTENDS TwoPhase
TC == INSTANCE LYT_TCommit
LYT_TCSpec == TC!TCSpec
LYT_Consistent == \A r1, r2 \in RM : ~(rmState[r1] = "committed" /\ rmState[r2] = "aborted")
\* Expected to be violated: these outcomes are all reachable.
LYT_NeverAllCommit == ~(\A r \in RM : rmState[r] = "committed")
LYT_NeverAllAbort == ~(\A r \in RM : rmState[r] = "aborted")
LYT_NeverCrashes == tmState # "crashed"
====
