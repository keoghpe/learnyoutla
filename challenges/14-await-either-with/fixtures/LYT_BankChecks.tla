---- MODULE LYT_BankChecks ----
\* The course's own versions of the properties, plus reachability checks.
EXTENDS Bank
LYT_NoOverdraft == \A a \in Accounts : bal[a] >= 0
LYT_Conserved == SumOver(bal, Accounts) = Start * Cardinality(Accounts)
\* Expected to be violated: money really can move, and everyone can finish.
LYT_NothingMoves == bal = [a \in Accounts |-> Start]
LYT_NeverAllDone == ~(\A c \in Clerks : pc[c] = "Done")
====
