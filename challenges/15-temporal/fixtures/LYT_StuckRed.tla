---- MODULE LYT_StuckRed ----
\* Broken: the light never changes from red (but it clears presses).
VARIABLES light, button
vars == <<light, button>>
Cycle(c) == CASE c = "red" -> "green" [] c = "green" -> "yellow" [] OTHER -> "red"
Init == light = "red" /\ button = FALSE
Press == ~button /\ button' = TRUE /\ UNCHANGED light
Change == button /\ button' = FALSE /\ UNCHANGED light
Next == Press \/ Change
Spec == Init /\ [][Next]_vars /\ WF_vars(Change)
P == INSTANCE LightProps
AlwaysValid == P!AlwaysValid
EventuallyGreen == P!EventuallyGreen
InfinitelyOftenRed == P!InfinitelyOftenRed
ButtonServed == P!ButtonServed
NoGreenToRed == P!NoGreenToRed
====
