---- MODULE Sets ----
EXTENDS Naturals, FiniteSets

Digits == 0..9

\* Filter: keep the elements that satisfy a condition.
Evens(S) == {x \in S : x % 2 = 0}

\* Map: apply an expression to every element.
Squares(S) == {x * x : x \in S}

InBoth(A, B) == A \cap B

OnlyInA(A, B) == A \ B

IsSubset(A, B) == A \subseteq B

Size(S) == Cardinality(S)

\* Filter the power set.
SubsetsOfSize(S, k) == {T \in SUBSET S : Cardinality(T) = k}

====
