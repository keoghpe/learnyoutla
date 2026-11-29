---- MODULE LYT_BufferRef ----
EXTENDS Naturals, Sequences
Capacity == 2
Items == {"a", "b"}
MaxItems == 3
VARIABLES buf, produced, consumed
vars == <<buf, produced, consumed>>
Init == buf = <<>> /\ produced = <<>> /\ consumed = <<>>
Put == /\ Len(produced) < MaxItems /\ Len(buf) < Capacity
       /\ \E item \in Items : buf' = Append(buf, item) /\ produced' = Append(produced, item)
       /\ consumed' = consumed
Get == /\ buf # <<>>
       /\ consumed' = Append(consumed, Head(buf)) /\ buf' = Tail(buf) /\ produced' = produced
Next == Put \/ Get
Spec == Init /\ [][Next]_vars
L == INSTANCE Buffer
LearnerSpec == L!Spec
====
