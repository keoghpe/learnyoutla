`Init` sets all three variables: `hour = 12 /\ period = "AM" /\ alarm = FALSE`.

`Toggle` is `alarm' = ~alarm` plus `UNCHANGED <<hour, period>>`.

---

In `Tick`, each variable gets its own conjunct. The hour uses an `IF`:

```
/\ hour' = IF hour = 12 THEN 1 ELSE hour + 1
```

The period only changes when the **current** hour is 11. Write another `IF`
for `period'` that tests `hour`, not `hour'`.

---

```
Tick == /\ hour' = IF hour = 12 THEN 1 ELSE hour + 1
        /\ period' = IF hour = 11
                       THEN (IF period = "AM" THEN "PM" ELSE "AM")
                       ELSE period
        /\ UNCHANGED alarm
```

There are 12 hours, 2 periods and 2 alarm settings, and every combination
is reachable, so TLC should find 48 states.
