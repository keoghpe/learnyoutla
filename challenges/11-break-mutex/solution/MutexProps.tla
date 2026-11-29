---- MODULE MutexProps ----

CONSTANT Procs

VARIABLE pc

TypeOK == pc \in [Procs -> {"idle", "waiting", "cs"}]

MutualExclusion == \A p, q \in Procs : (p # q) => ~(pc[p] = "cs" /\ pc[q] = "cs")

====
