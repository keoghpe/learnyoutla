---- MODULE LYT_IgnoresButton ----
\* Broken: the light cycles correctly but never clears a press.
VARIABLES light, button
vars == <<light, button>>
Cycle(c) == CASE c = "red" -> "green" [] c = "green" -> "yellow" [] OTHER -> "red"
Init == light = "red" /\ button = FALSE
Press == ~button /\ button' = TRUE /\ UNCHANGED light
Change == light' = Cycle(light) /\ UNCHANGED button
Next == Press \/ Change
Spec == Init /\ [][Next]_vars /\ WF_vars(Change)
P == INSTANCE LightProps
AlwaysValid == P!AlwaysValid
EventuallyGreen == P!EventuallyGreen
InfinitelyOftenRed == P!InfinitelyOftenRed
ButtonServed == P!ButtonServed
NoGreenToRed == P!NoGreenToRed
====
