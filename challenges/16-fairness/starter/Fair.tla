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

BFinishes == TRUE

ALetsGo == TRUE

WeakSpec == Spec

StrongSpec == Spec

====
