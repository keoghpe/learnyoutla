---- MODULE LightProps ----

VARIABLES light, button

Colors == {"red", "green", "yellow"}

AlwaysValid == [](light \in Colors /\ button \in BOOLEAN)

EventuallyGreen == <>(light = "green")

InfinitelyOftenRed == []<>(light = "red")

ButtonServed == button ~> ~button

NoGreenToRed == [][light = "green" => light' # "red"]_light

====
