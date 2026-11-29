---- MODULE LiveProps ----

CONSTANT Procs

VARIABLE pc

Trying(p) == pc[p] \notin {"idle", "cs"}

SomeoneEnters == (\E p \in Procs : Trying(p)) ~> (\E p \in Procs : pc[p] = "cs")

EveryoneEnters == \A p \in Procs : Trying(p) ~> (pc[p] = "cs")

====
