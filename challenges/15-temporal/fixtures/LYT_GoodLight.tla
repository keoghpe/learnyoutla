---- MODULE LYT_GoodLight ----
\* Correct: red, green, yellow, red, ... A press is cleared when the light turns red.
VARIABLES light, button
vars == <<light, button>>
Cycle(c) == CASE c = "red" -> "green" [] c = "green" -> "yellow" [] OTHER -> "red"
Init == light = "red" /\ button = FALSE
Press == ~button /\ button' = TRUE /\ UNCHANGED light
Change == light' = Cycle(light) /\ button' = (IF Cycle(light) = "red" THEN FALSE ELSE button)
Next == Press \/ Change
Spec == Init /\ [][Next]_vars /\ WF_vars(Change)
P == INSTANCE LightProps
AlwaysValid == P!AlwaysValid
EventuallyGreen == P!EventuallyGreen
InfinitelyOftenRed == P!InfinitelyOftenRed
ButtonServed == P!ButtonServed
NoGreenToRed == P!NoGreenToRed
====
