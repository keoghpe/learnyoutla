---- MODULE LYT_JugsRef ----
EXTENDS Naturals
VARIABLES small, big
vars == <<small, big>>
Init == small = 0 /\ big = 0
Pour(from, to, cap) == IF from < cap - to THEN from ELSE cap - to
Next == \/ small' = 3 /\ big' = big
        \/ big' = 5 /\ small' = small
        \/ small' = 0 /\ big' = big
        \/ big' = 0 /\ small' = small
        \/ small' = small - Pour(small, big, 5) /\ big' = big + Pour(small, big, 5)
        \/ big' = big - Pour(big, small, 3) /\ small' = small + Pour(big, small, 3)
Spec == Init /\ [][Next]_vars
L == INSTANCE Jugs
LearnerSpec == L!Spec
====
