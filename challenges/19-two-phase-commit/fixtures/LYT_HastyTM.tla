---- MODULE LYT_HastyTM ----
\* Broken: the TM commits as soon as one RM has prepared.
CONSTANT RM
VARIABLES rmState, tmState, tmPrepared, msgs
Init == rmState = [r \in RM |-> "working"] /\ tmState = "init" /\ tmPrepared = {} /\ msgs = {}
Commit == tmState = "init" /\ tmPrepared # {} /\ tmState' = "done" /\ msgs' = msgs \cup {[type |-> "Commit"]}
          /\ UNCHANGED <<rmState, tmPrepared>>
RcvPrepared(r) == tmState = "init" /\ [type |-> "Prepared", rm |-> r] \in msgs /\ tmPrepared' = tmPrepared \cup {r}
                  /\ UNCHANGED <<rmState, tmState, msgs>>
Prepare(r) == rmState[r] = "working" /\ rmState' = [rmState EXCEPT ![r] = "prepared"]
              /\ msgs' = msgs \cup {[type |-> "Prepared", rm |-> r]} /\ UNCHANGED <<tmState, tmPrepared>>
GiveUp(r) == rmState[r] = "working" /\ rmState' = [rmState EXCEPT ![r] = "aborted"] /\ UNCHANGED <<tmState, tmPrepared, msgs>>
RcvCommit(r) == [type |-> "Commit"] \in msgs /\ rmState[r] = "prepared"
                /\ rmState' = [rmState EXCEPT ![r] = "committed"] /\ UNCHANGED <<tmState, tmPrepared, msgs>>
Next == Commit \/ \E r \in RM : RcvPrepared(r) \/ Prepare(r) \/ GiveUp(r) \/ RcvCommit(r)
L == INSTANCE TwoPhase
Consistent == L!Consistent
====
