Each property is one operator applied to a simple formula:

- `AlwaysValid == [](light \in {"red", "green", "yellow"} /\ button \in BOOLEAN)`
- `EventuallyGreen == <>(light = "green")`

---

"Infinitely often" is `[]<>`. "Whenever P, eventually Q" is `P ~> Q`. So
`ButtonServed` is `button ~> ~button`.

`<>[](light = "red")` is different from `[]<>(light = "red")`. It says the
light eventually stays red **forever**, which a working light never does.

---

`NoGreenToRed` says that in every step that changes `light`, if the light
was green, the new light isn't red:

```
NoGreenToRed == [][light = "green" => light' # "red"]_light
```
