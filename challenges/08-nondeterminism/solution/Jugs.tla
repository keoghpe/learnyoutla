---- MODULE Jugs ----
EXTENDS Naturals

VARIABLES small, big

vars == <<small, big>>

Min(a, b) == IF a < b THEN a ELSE b

TypeOK == /\ small \in 0..3
          /\ big \in 0..5

Init == /\ small = 0
        /\ big = 0

FillSmall == /\ small' = 3
             /\ UNCHANGED big

FillBig == /\ big' = 5
           /\ UNCHANGED small

EmptySmall == /\ small' = 0
              /\ UNCHANGED big

EmptyBig == /\ big' = 0
            /\ UNCHANGED small

SmallToBig == LET amount == Min(small, 5 - big)
              IN  /\ small' = small - amount
                  /\ big' = big + amount

BigToSmall == LET amount == Min(big, 3 - small)
              IN  /\ big' = big - amount
                  /\ small' = small + amount

Next == \/ FillSmall \/ FillBig
        \/ EmptySmall \/ EmptyBig
        \/ SmallToBig \/ BigToSmall

Spec == Init /\ [][Next]_vars

NotSolved == big # 4

====
