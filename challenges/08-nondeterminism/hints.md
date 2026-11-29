The fills and empties each set one jug and leave the other alone:

```
FillSmall == small' = 3 /\ UNCHANGED big
```

`NotSolved` is just `big # 4`. (`#` means "not equal". You can also write
`/=`.)

---

When you pour small into big, the amount that moves is whichever runs out
first: the water in the small jug, or the space left in the big one.

```
Min(a, b) == IF a < b THEN a ELSE b

SmallToBig == LET amount == Min(small, 5 - big)
              IN  /\ small' = small - amount
                  /\ big' = big + amount
```

---

`BigToSmall` is the mirror image: `Min(big, 3 - small)`.

If TLC says your spec has more than 16 states, a pour is probably moving
too much water (check `TypeOK`), or a step is changing a jug it shouldn't.
