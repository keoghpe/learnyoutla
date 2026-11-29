---- MODULE Funcs ----
EXTENDS Naturals, Sequences

SquareFn(S) == [n \in S |-> n * n]

Range(f) == {f[x] : x \in DOMAIN f}

Increment(f, k) == [f EXCEPT ![k] = @ + 1]

IsInjective(f) == \A a, b \in DOMAIN f : f[a] = f[b] => a = b

Injections(S, T) == {f \in [S -> T] : IsInjective(f)}

Birthday(p) == [p EXCEPT !.age = @ + 1]

Adults(people) == {p \in people : p.age >= 18}

Names(people) == {p.name : p \in people}

Swap(t) == <<t[2], t[1]>>

Reverse(s) == [i \in 1..Len(s) |-> s[Len(s) - i + 1]]

====
