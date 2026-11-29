---- MODULE LYT_LeakyBank ----
\* Broken: every transfer charges a fee of 1, and the fee goes nowhere. It never
\* overdraws, but money vanishes.
EXTENDS Naturals
CONSTANTS Accounts, Clerks
VARIABLES bal, owner, pc, from, to, amt
Init == /\ bal = [a \in Accounts |-> 2] /\ owner = [a \in Accounts |-> "none"]
        /\ pc = [c \in Clerks |-> "Pick"]
        /\ from = [c \in Clerks |-> "none"] /\ to = [c \in Clerks |-> "none"] /\ amt = [c \in Clerks |-> 0]
Move(c) == /\ pc[c] = "Pick"
           /\ \E f \in Accounts : \E t \in Accounts \ {f} :
                /\ bal[f] >= 2
                /\ bal' = [bal EXCEPT ![f] = @ - 2, ![t] = @ + 1]
           /\ pc' = [pc EXCEPT ![c] = "Done"] /\ UNCHANGED <<owner, from, to, amt>>
Next == \E c \in Clerks : Move(c)
L == INSTANCE Bank
NoOverdraft == L!NoOverdraft
MoneyConserved == L!MoneyConserved
====
