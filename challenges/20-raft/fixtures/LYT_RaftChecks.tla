---- MODULE LYT_RaftChecks ----
EXTENDS Raft
LYT_ElectionSafety == \A a, b \in Servers :
    (role[a] = "leader" /\ role[b] = "leader" /\ currentTerm[a] = currentTerm[b]) => a = b
LYT_LogMatching == \A a, b \in Servers : \A i \in 1..MaxLogLen :
    (i <= Len(log[a]) /\ i <= Len(log[b]) /\ log[a][i] = log[b][i])
      => SubSeq(log[a], 1, i) = SubSeq(log[b], 1, i)
LYT_CommittedAgree == \A e1, e2 \in committed : e1[1] = e2[1] => e1[2] = e2[2]
\* Expected to be violated: these things can all happen.
LYT_NoLeader == \A s \in Servers : role[s] # "leader"
LYT_NothingCommitted == committed = {}
LYT_NoSecondLeader == ~(\E s \in Servers : role[s] = "leader" /\ currentTerm[s] >= 2)
LYT_NeverOverwrites == [][\A s \in Servers : Len(log'[s]) >= Len(log[s]) =>
                            SubSeq(log'[s], 1, Len(log[s])) = log[s]]_log
====
