---- MODULE Euclid ----
EXTENDS Naturals, TLC

CONSTANT N

Divides(d, n) == \E k \in 0..n : d * k = n

CommonDivisors(a, b) == {d \in 1..a : Divides(d, a) /\ Divides(d, b)}

GCD(a, b) == CHOOSE g \in CommonDivisors(a, b) :
                 \A h \in CommonDivisors(a, b) : h <= g

(*--algorithm euclid
variables x \in 1..N, y \in 1..N, u = x, v = y;
begin
  Loop:
    while u # v do
      if u > v then
        u := u - v;
      else
        v := v - u;
      end if;
    end while;
  Check:
    assert u = GCD(x, y);
end algorithm; *)

PartialCorrectness == pc = "Done" => u = GCD(x, y)

====
