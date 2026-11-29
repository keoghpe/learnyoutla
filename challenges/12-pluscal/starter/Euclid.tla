---- MODULE Euclid ----
EXTENDS Naturals, TLC

CONSTANT N

Divides(d, n) == \E k \in 0..n : d * k = n

GCD(a, b) == 1   \* the largest number that divides both a and b

(*--algorithm euclid
variables x \in 1..N, y \in 1..N, u = x, v = y;
begin
  Loop:
    skip;   \* replace this with Euclid's loop
  Check:
    assert u = GCD(x, y);
end algorithm; *)

\* Run `learnyoutla translate`, then define this below the translation.
PartialCorrectness == TRUE

====
