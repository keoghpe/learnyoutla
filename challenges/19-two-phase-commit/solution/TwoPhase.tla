---- MODULE TwoPhase ----
\* Two-phase commit: a transaction manager (TM) and resource managers (RMs).

CONSTANT RM     \* the resource managers, e.g. {r1, r2, r3}

VARIABLES rmState,      \* each RM's state
          tmState,      \* the TM's state
          tmPrepared,   \* the RMs the TM knows have prepared
          msgs          \* messages in flight (never removed)

vars == <<rmState, tmState, tmPrepared, msgs>>

Messages == [type : {"Prepared"}, rm : RM] \cup [type : {"Commit", "Abort"}]

TypeOK == /\ rmState \in [RM -> {"working", "prepared", "committed", "aborted"}]
          /\ tmState \in {"init", "done", "crashed"}
          /\ tmPrepared \subseteq RM
          /\ msgs \subseteq Messages

Init == /\ rmState = [r \in RM |-> "working"]
        /\ tmState = "init"
        /\ tmPrepared = {}
        /\ msgs = {}

\* ---- The transaction manager ----

TMRcvPrepared(r) == /\ tmState = "init"
                    /\ [type |-> "Prepared", rm |-> r] \in msgs
                    /\ tmPrepared' = tmPrepared \cup {r}
                    /\ UNCHANGED <<rmState, tmState, msgs>>

TMCommit == /\ tmState = "init"
            /\ tmPrepared = RM
            /\ tmState' = "done"
            /\ msgs' = msgs \cup {[type |-> "Commit"]}
            /\ UNCHANGED <<rmState, tmPrepared>>

TMAbort == /\ tmState = "init"
           /\ tmState' = "done"
           /\ msgs' = msgs \cup {[type |-> "Abort"]}
           /\ UNCHANGED <<rmState, tmPrepared>>

\* ---- The resource managers ----

RMPrepare(r) == /\ rmState[r] = "working"
                /\ rmState' = [rmState EXCEPT ![r] = "prepared"]
                /\ msgs' = msgs \cup {[type |-> "Prepared", rm |-> r]}
                /\ UNCHANGED <<tmState, tmPrepared>>

RMChooseToAbort(r) == /\ rmState[r] = "working"
                      /\ rmState' = [rmState EXCEPT ![r] = "aborted"]
                      /\ UNCHANGED <<tmState, tmPrepared, msgs>>

RMRcvCommitMsg(r) == /\ [type |-> "Commit"] \in msgs
                     /\ rmState' = [rmState EXCEPT ![r] = "committed"]
                     /\ UNCHANGED <<tmState, tmPrepared, msgs>>

RMRcvAbortMsg(r) == /\ [type |-> "Abort"] \in msgs
                    /\ rmState' = [rmState EXCEPT ![r] = "aborted"]
                    /\ UNCHANGED <<tmState, tmPrepared, msgs>>

Next == \/ TMCommit \/ TMAbort
        \/ \E r \in RM : \/ TMRcvPrepared(r)
                         \/ RMPrepare(r) \/ RMChooseToAbort(r)
                         \/ RMRcvCommitMsg(r) \/ RMRcvAbortMsg(r)

Spec == Init /\ [][Next]_vars

\* ---- Properties ----

Consistent == \A r1, r2 \in RM : ~(rmState[r1] = "committed" /\ rmState[r2] = "aborted")

AllDecide == <>(\A r \in RM : rmState[r] \in {"committed", "aborted"})

Fairness == /\ WF_vars(TMCommit) /\ WF_vars(TMAbort)
            /\ \A r \in RM : /\ WF_vars(TMRcvPrepared(r))
                             /\ WF_vars(RMRcvCommitMsg(r))
                             /\ WF_vars(RMRcvAbortMsg(r))

FairSpec == Spec /\ Fairness

\* ---- Crashes ----

TMCrash == /\ tmState = "init"
           /\ tmState' = "crashed"
           /\ UNCHANGED <<rmState, tmPrepared, msgs>>

CrashSpec == Init /\ [][Next \/ TMCrash]_vars

CrashFairSpec == CrashSpec /\ Fairness

====
