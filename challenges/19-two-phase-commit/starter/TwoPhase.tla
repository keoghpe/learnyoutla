---- MODULE TwoPhase ----
\* Two-phase commit: a transaction manager (TM) and resource managers (RMs).

CONSTANT RM     \* the resource managers, e.g. {r1, r2, r3}

VARIABLES rmState,      \* each RM's state
          tmState,      \* the TM's state
          tmPrepared,   \* the RMs the TM knows have prepared
          msgs          \* messages in flight (never removed)

vars == <<rmState, tmState, tmPrepared, msgs>>

Messages == [type : {"Prepared"}, rm : RM] \cup [type : {"Commit", "Abort"}]

TypeOK == TRUE

Init == FALSE

\* ---- The transaction manager ----
\* TMRcvPrepared(r), TMCommit, TMAbort

\* ---- The resource managers ----
\* RMPrepare(r), RMChooseToAbort(r), RMRcvCommitMsg(r), RMRcvAbortMsg(r)

Next == FALSE

Spec == Init /\ [][Next]_vars

\* ---- Properties ----

Consistent == TRUE

AllDecide == TRUE

FairSpec == Spec

\* ---- Crashes ----

TMCrash == FALSE

CrashSpec == Spec

CrashFairSpec == FairSpec

====
