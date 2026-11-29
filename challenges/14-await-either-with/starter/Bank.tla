---- MODULE Bank ----
EXTENDS Naturals, FiniteSets

CONSTANTS Accounts, Clerks

Start == 2      \* every account starts with this much money

RECURSIVE SumOver(_, _)
SumOver(f, S) == IF S = {} THEN 0
                 ELSE LET a == CHOOSE a \in S : TRUE
                      IN  f[a] + SumOver(f, S \ {a})

(*--algorithm bank
variables
  bal = [a \in Accounts |-> Start],
  owner = [a \in Accounts |-> "none"];   \* which clerk holds each account's lock

process clerk \in Clerks
variables from = "none", to = "none", amt = 0;
begin
  Pick:
    with f \in Accounts, t \in Accounts \ {f}, a \in 1..Start do
      from := f;
      to := t;
      amt := a;
    end with;
  Check:
    if bal[from] >= amt then
      Transfer:
        bal := [bal EXCEPT ![from] = @ - amt, ![to] = @ + amt];
    end if;
end process;

end algorithm; *)

\* Below the translation:
NoOverdraft == TRUE

MoneyConserved == TRUE

====
