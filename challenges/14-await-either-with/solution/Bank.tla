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
  Lock:
    \* Take both locks in one step, so two clerks can't each hold one.
    await owner[from] = "none" /\ owner[to] = "none";
    owner := [owner EXCEPT ![from] = self, ![to] = self];
  Transfer:
    either
      if bal[from] >= amt then
        bal := [bal EXCEPT ![from] = @ - amt, ![to] = @ + amt];
      end if;
    or
      skip;   \* the customer changes their mind
    end either;
  Unlock:
    owner := [owner EXCEPT ![from] = "none", ![to] = "none"];
end process;

end algorithm; *)

NoOverdraft == \A a \in Accounts : bal[a] >= 0

MoneyConserved == SumOver(bal, Accounts) = Start * Cardinality(Accounts)

====
