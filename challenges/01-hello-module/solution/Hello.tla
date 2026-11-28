---- MODULE Hello ----
EXTENDS Naturals

Answer == 42

Double(n) == 2 * n

Square(n) == n * n

\* An operator whose body is a boolean expression is a predicate.
IsEven(n) == n % 2 = 0

Max(a, b) == IF a >= b THEN a ELSE b

Greeting == "Hello, TLA+!"

====
