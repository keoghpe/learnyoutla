---- MODULE LYT_StuckGreen ----
\* Broken: the light goes green once and stays green.
VARIABLES light, button
vars == <<light, button>>
Cycle(c) == CASE c = "red" -> "green" [] c = "green" -> "yellow" [] OTHER -> "red"
Init == light = "red" /\ button = FALSE
Press == ~button /\ button' = TRUE /\ UNCHANGED light
Change == light = "red" /\ light' = "green" /\ UNCHANGED button
Next == Press \/ Change
Spec == Init /\ [][Next]_vars /\ WF_vars(Change)
P == INSTANCE LightProps
AlwaysValid == P!AlwaysValid
EventuallyGreen == P!EventuallyGreen
InfinitelyOftenRed == P!InfinitelyOftenRed
ButtonServed == P!ButtonServed
NoGreenToRed == P!NoGreenToRed
====
