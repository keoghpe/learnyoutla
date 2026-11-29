---- MODULE Traffic ----

VARIABLES ns, ew, turn

vars == <<ns, ew, turn>>

Colors == {"green", "yellow", "red"}

Init == /\ ns = "red"
        /\ ew = "red"
        /\ turn = "ns"

NSGreen == /\ ns = "red" /\ ew = "red" /\ turn = "ns"
           /\ ns' = "green"
           /\ turn' = "ew"
           /\ UNCHANGED ew

NSYellow == /\ ns = "green"
            /\ ns' = "yellow"
            /\ UNCHANGED <<ew, turn>>

NSRed == /\ ns = "yellow"
         /\ ns' = "red"
         /\ UNCHANGED <<ew, turn>>

EWGreen == /\ ns = "red" /\ ew = "red" /\ turn = "ew"
           /\ ew' = "green"
           /\ turn' = "ns"
           /\ UNCHANGED ns

EWYellow == /\ ew = "green"
            /\ ew' = "yellow"
            /\ UNCHANGED <<ns, turn>>

EWRed == /\ ew = "yellow"
         /\ ew' = "red"
         /\ UNCHANGED <<ns, turn>>

Next == NSGreen \/ NSYellow \/ NSRed \/ EWGreen \/ EWYellow \/ EWRed

Spec == Init /\ [][Next]_vars

TypeOK == /\ ns \in Colors
          /\ ew \in Colors
          /\ turn \in {"ns", "ew"}

Safe == ns = "red" \/ ew = "red"

====
