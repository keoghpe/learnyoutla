---- MODULE Logic ----
EXTENDS Naturals

AllPositive(S) == \A x \in S : x > 0

HasEven(S) == \E x \in S : x % 2 = 0

\* k never needs to be bigger than n (for d >= 1), so 0..n is enough.
Divides(d, n) == \E k \in 0..n : d * k = n

IsPrime(n) ==
    /\ n > 1
    /\ \A d \in 2..(n - 1) : ~Divides(d, n)

Primes(S) == {n \in S : IsPrime(n)}

IsMax(m, S) ==
    /\ m \in S
    /\ \A x \in S : x <= m

PairSumsTo(S, t) == \E a, b \in S : a # b /\ a + b = t

\* Booleans are values too, so "different" works on them.
Xor(p, q) == p # q

====
