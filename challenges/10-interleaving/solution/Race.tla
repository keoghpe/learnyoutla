---- MODULE Race ----
EXTENDS Naturals, FiniteSets

CONSTANT Procs

VARIABLES x, pc, tmp, lock

vars == <<x, pc, tmp, lock>>

TypeOK == /\ x \in Nat
          /\ pc \in [Procs -> {"read", "write", "done"}]
          /\ tmp \in [Procs -> Nat]
          /\ lock \in Procs \cup {"none"}

Init == /\ x = 0
        /\ pc = [p \in Procs |-> "read"]
        /\ tmp = [p \in Procs |-> 0]
        /\ lock = "none"

\* Without a lock: read x into tmp[p], then (later) write tmp[p] + 1 back.
Read(p) == /\ pc[p] = "read"
           /\ tmp' = [tmp EXCEPT ![p] = x]
           /\ pc' = [pc EXCEPT ![p] = "write"]
           /\ UNCHANGED <<x, lock>>

Write(p) == /\ pc[p] = "write"
            /\ x' = tmp[p] + 1
            /\ pc' = [pc EXCEPT ![p] = "done"]
            /\ UNCHANGED <<tmp, lock>>

\* Everyone has finished, so nothing more happens.
Finished == /\ \A p \in Procs : pc[p] = "done"
            /\ UNCHANGED vars

RacyNext == (\E p \in Procs : Read(p) \/ Write(p)) \/ Finished

RacySpec == Init /\ [][RacyNext]_vars

\* With a lock: take it when reading, give it back after writing.
LockedRead(p) == /\ pc[p] = "read"
                 /\ lock = "none"
                 /\ lock' = p
                 /\ tmp' = [tmp EXCEPT ![p] = x]
                 /\ pc' = [pc EXCEPT ![p] = "write"]
                 /\ UNCHANGED x

LockedWrite(p) == /\ pc[p] = "write"
                  /\ x' = tmp[p] + 1
                  /\ pc' = [pc EXCEPT ![p] = "done"]
                  /\ lock' = "none"
                  /\ UNCHANGED tmp

LockedNext == (\E p \in Procs : LockedRead(p) \/ LockedWrite(p)) \/ Finished

LockedSpec == Init /\ [][LockedNext]_vars

Correct == (\A p \in Procs : pc[p] = "done") => x = Cardinality(Procs)

====
