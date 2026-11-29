---- MODULE LYT_Blue ----
\* Broken: after yellow, the light turns blue for a moment.
VARIABLES light, button
vars == <<light, button>>
Cycle(c) == CASE c = "red" -> "green" [] c = "green" -> "yellow" [] OTHER -> "red"
Init == light = "red" /\ button = FALSE
Press == ~button /\ button' = TRUE /\ UNCHANGED light
Change == light' = (CASE light = "yellow" -> "blue" [] light = "blue" -> "red" [] OTHER -> Cycle(light)) /\ button' = (IF light = "blue" THEN FALSE ELSE button)
Next == Press \/ Change
Spec == Init /\ [][Next]_vars /\ WF_vars(Change)
P == INSTANCE LightProps
AlwaysValid == P!AlwaysValid
EventuallyGreen == P!EventuallyGreen
InfinitelyOftenRed == P!InfinitelyOftenRed
ButtonServed == P!ButtonServed
NoGreenToRed == P!NoGreenToRed
====
