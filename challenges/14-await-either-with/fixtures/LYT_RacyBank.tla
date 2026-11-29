---- MODULE LYT_RacyBank ----
\* Broken: checks the balance in one step and moves the money in another.
EXTENDS Naturals
CONSTANTS Accounts, Clerks
VARIABLES bal, owner, pc, from, to, amt
Init == /\ bal = [a \in Accounts |-> 2] /\ owner = [a \in Accounts |-> "none"]
        /\ pc = [c \in Clerks |-> "Pick"]
        /\ from = [c \in Clerks |-> "none"] /\ to = [c \in Clerks |-> "none"] /\ amt = [c \in Clerks |-> 0]
Pick(c) == /\ pc[c] = "Pick"
           /\ \E f \in Accounts : \E t \in Accounts \ {f} : \E a \in 1..2 :
                from' = [from EXCEPT ![c] = f] /\ to' = [to EXCEPT ![c] = t] /\ amt' = [amt EXCEPT ![c] = a]
           /\ pc' = [pc EXCEPT ![c] = "Check"] /\ UNCHANGED <<bal, owner>>
Check(c) == /\ pc[c] = "Check"
            /\ pc' = [pc EXCEPT ![c] = IF bal[from[c]] >= amt[c] THEN "Transfer" ELSE "Done"]
            /\ UNCHANGED <<bal, owner, from, to, amt>>
Transfer(c) == /\ pc[c] = "Transfer"
               /\ bal' = [bal EXCEPT ![from[c]] = @ - amt[c], ![to[c]] = @ + amt[c]]
               /\ pc' = [pc EXCEPT ![c] = "Done"] /\ UNCHANGED <<owner, from, to, amt>>
Next == \E c \in Clerks : Pick(c) \/ Check(c) \/ Transfer(c)
L == INSTANCE Bank
NoOverdraft == L!NoOverdraft
MoneyConserved == L!MoneyConserved
====
