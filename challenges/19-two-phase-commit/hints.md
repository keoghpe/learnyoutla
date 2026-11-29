The TM's actions all require `tmState = "init"`:

```
TMCommit == /\ tmState = "init"
            /\ tmPrepared = RM
            /\ tmState' = "done"
            /\ msgs' = msgs \cup {[type |-> "Commit"]}
            /\ UNCHANGED <<rmState, tmPrepared>>
```

`TMAbort` is the same without the `tmPrepared = RM` guard, sending `Abort`.
`TMRcvPrepared(r)` adds `r` to `tmPrepared` if
`[type |-> "Prepared", rm |-> r] \in msgs`.

---

`RMPrepare(r)` and `RMChooseToAbort(r)` both need `rmState[r] = "working"`.
Only `RMPrepare` sends a message. `RMRcvCommitMsg(r)` and `RMRcvAbortMsg(r)`
need the decision message in `msgs`, and set the RM's state.

`Consistent == \A r1, r2 \in RM : ~(rmState[r1] = "committed" /\ rmState[r2] = "aborted")`

---

```
Fairness == /\ WF_vars(TMCommit) /\ WF_vars(TMAbort)
            /\ \A r \in RM : /\ WF_vars(TMRcvPrepared(r))
                             /\ WF_vars(RMRcvCommitMsg(r))
                             /\ WF_vars(RMRcvAbortMsg(r))
FairSpec == Spec /\ Fairness

TMCrash == tmState = "init" /\ tmState' = "crashed"
           /\ UNCHANGED <<rmState, tmPrepared, msgs>>
CrashSpec == Init /\ [][Next \/ TMCrash]_vars
CrashFairSpec == CrashSpec /\ Fairness
```
