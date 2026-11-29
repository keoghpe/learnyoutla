---- MODULE Fair ----
\* Two processes share a lock. Process a uses it over and over. Process b only
\* needs it once: it takes the lock, then releases it and is done.

VARIABLES holder, bDone

vars == <<holder, bDone>>

Init == /\ holder = "none"
        /\ bDone = FALSE

AcquireA == /\ holder = "none"
            /\ holder' = "a"
            /\ UNCHANGED bDone

ReleaseA == /\ holder = "a"
            /\ holder' = "none"
            /\ UNCHANGED bDone

AcquireB == /\ holder = "none"
            /\ ~bDone
            /\ holder' = "b"
            /\ UNCHANGED bDone

ReleaseB == /\ holder = "b"
            /\ holder' = "none"
            /\ bDone' = TRUE

Next == AcquireA \/ ReleaseA \/ AcquireB \/ ReleaseB

Spec == Init /\ [][Next]_vars

\* ---- Your definitions ----

BFinishes == <>bDone

ALetsGo == (holder = "a") ~> (holder # "a")

WeakSpec == /\ Spec
            /\ WF_vars(AcquireA) /\ WF_vars(ReleaseA)
            /\ WF_vars(AcquireB) /\ WF_vars(ReleaseB)

StrongSpec == /\ Spec
              /\ WF_vars(ReleaseA)
              /\ SF_vars(AcquireB)
              /\ WF_vars(ReleaseB)

====
