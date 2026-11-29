---- MODULE LYT_WrongAnswer ----
\* Broken: jumps straight to Done without computing anything.
EXTENDS Naturals
CONSTANT N
VARIABLES x, y, u, v, pc
Init == x \in 1..N /\ y \in 1..N /\ u = x /\ v = y /\ pc = "Loop"
Next == pc = "Loop" /\ pc' = "Done" /\ UNCHANGED <<x, y, u, v>>
L == INSTANCE Euclid
PartialCorrectness == L!PartialCorrectness
====
