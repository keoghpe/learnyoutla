`GCD` is a `CHOOSE`, like `Max` in the recursion challenge. First define the
set of common divisors:

```
CommonDivisors(a, b) == {d \in 1..a : Divides(d, a) /\ Divides(d, b)}
```

then choose the largest element of it.

---

The loop:

```
Loop:
  while u # v do
    if u > v then
      u := u - v;
    else
      v := v - u;
    end if;
  end while;
```

---

After running `learnyoutla translate`, add this below the
`\* END TRANSLATION` line:

```
PartialCorrectness == pc = "Done" => u = GCD(x, y)
```

If `verify` finds a different number of states, check that you have exactly
two labels, `Loop` and `Check`, and that the loop body has no labels of its
own.
