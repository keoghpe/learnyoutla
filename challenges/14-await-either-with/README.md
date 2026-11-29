# await, either and with: concurrent bank transfers

This is the last PlusCal challenge. You'll take a bank that loses money
under concurrency and make it correct. On the way, TLC will catch you
introducing a classic deadlock.

## Three new statements

**`await`** blocks until a condition is true:

```
Lock:
  await lock = "free";
  lock := self;
```

In the translation, `await c` becomes a guard. The `Lock` step simply can't
happen until `c` holds. Since the whole label is one atomic step, checking
the lock and taking it happen together, so nobody can sneak in between.

**`with`** chooses a value nondeterministically. TLC tries every choice:

```
with acct \in Accounts, amount \in 1..10 do
  target := acct;
  size := amount;
end with;
```

**`either`** chooses between branches nondeterministically. TLC tries every
branch:

```
either
  send := TRUE;      \* maybe the message is sent
or
  skip;              \* maybe it's dropped
end either;
```

`with` translates to `\E`, and `either` translates to `\/`. They're the
PlusCal spelling of the nondeterminism from the jugs challenge.

## Deadlock, again

If processes wait on each other in a cycle, none of them can move. If
they're not all finished, TLC reports a **deadlock** with a trace leading to
the stuck state. (A process that's finished isn't stuck. The translation
adds a `Terminating` step for when everything is done.)

## Your task

`Bank.tla` models clerks who each make one transfer between two different
accounts. Every account starts with `Start` dollars. Right now a clerk checks
the balance in one step (`Check`) and moves the money in another
(`Transfer`).

1. Below the translation, define two invariants:
   - `NoOverdraft`: no account's balance is below 0.
   - `MoneyConserved`: the balances add up to `Start` times the number of
     accounts. `SumOver(bal, Accounts)` adds them up for you.

   Run `learnyoutla run` and watch `NoOverdraft` fail. Two clerks both see
   enough money, and then both withdraw.

2. Fix it with **locks**. The `owner` variable records which clerk, if any,
   holds each account's lock. A clerk should take the locks on both of its
   accounts, then (in a later step) do the transfer, then release both locks.

   The obvious way is to lock `from`, then lock `to`, in two steps. Try it
   and run TLC. Read the deadlock trace, and then fix your locking so it
   can't happen. You can fix it in more than one way.

3. Add a customer who changes their mind: at the transfer step, `either` the
   transfer happens (if there's enough money), `or` nothing happens.

Keep the variables as they are: `bal`, `owner`, and the clerk variables
`from`, `to` and `amt`. `verify` uses them to check your bank with 2 and 3
clerks, to make sure money really does move and every clerk can finish, and
to run your invariants against two broken banks.

## Background

Bank transfers are a favorite TLA+ teaching example. Hillel Wayne's
*Learn TLA+* (https://learntla.com) is a good next read, and builds a similar
wire-transfer spec in PlusCal.
