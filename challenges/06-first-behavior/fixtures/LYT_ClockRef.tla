---- MODULE LYT_ClockRef ----
\* The clock described in the README, used to compare against yours.
EXTENDS Naturals
VARIABLES hour, period, alarm
vars == <<hour, period, alarm>>
Init == hour = 12 /\ period = "AM" /\ alarm = FALSE
Tick == /\ hour' = IF hour = 12 THEN 1 ELSE hour + 1
        /\ period' = IF hour = 11 THEN (IF period = "AM" THEN "PM" ELSE "AM") ELSE period
        /\ alarm' = alarm
Toggle == alarm' = ~alarm /\ hour' = hour /\ period' = period
Next == Tick \/ Toggle
Spec == Init /\ [][Next]_vars

Learner == INSTANCE Clock
LearnerSpec == Learner!Spec
====
