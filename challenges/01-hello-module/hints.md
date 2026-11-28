Every definition is `Name == expression` or `Name(params) == expression`.
There's no `return` and no braces: the expression after `==` is the value.
Look at `Triple(n) == n * 3` in the README.

---

For `IsEven`, use the remainder operator: a number is even when its
remainder after dividing by 2 is 0. Remember that `=` compares, so
`IsEven(n) == <something> = 0` is a boolean.

---

For `Max`, use `IF ... THEN ... ELSE ...`:

```
Max(a, b) == IF a >= b THEN ... ELSE ...
```

`Greeting` is just a string literal in double quotes, with the exact text
`Hello, TLA+!`.
