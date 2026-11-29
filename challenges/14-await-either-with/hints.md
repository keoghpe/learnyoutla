```
NoOverdraft == \A a \in Accounts : bal[a] >= 0

MoneyConserved == SumOver(bal, Accounts) = Start * Cardinality(Accounts)
```

---

The deadlock happens when clerk 1 holds alice's lock and waits for bob's,
while clerk 2 holds bob's and waits for alice's. The simplest fix is to take
**both** locks in a single step, so a clerk never holds just one:

```
Lock:
  await owner[from] = "none" /\ owner[to] = "none";
  owner := [owner EXCEPT ![from] = self, ![to] = self];
```

(The other classic fix is to always take locks in the same global order.)

---

After `Lock`:

```
Transfer:
  either
    if bal[from] >= amt then
      bal := [bal EXCEPT ![from] = @ - amt, ![to] = @ + amt];
    end if;
  or
    skip;
  end either;
Unlock:
  owner := [owner EXCEPT ![from] = "none", ![to] = "none"];
```
