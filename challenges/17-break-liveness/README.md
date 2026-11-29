# Break the spec: deadlock, livelock and starvation

Mutual exclusion is a safety property: two processes are never in the
critical section together. A lock that never lets **anyone** in satisfies it
perfectly. To rule out useless locks you need liveness properties. There are
three classic ways for liveness to fail:

- **Deadlock**: everyone's stuck waiting for each other, and nobody can take
  a step. (TLC finds these on its own, but only if they leave the system
  with no possible next state.)
- **Livelock**: everyone keeps taking steps, but nobody makes progress.
  Imagine two people in a corridor who keep stepping aside the same way.
  TLC's deadlock check can't see this, because steps are still happening.
- **Starvation**: the system as a whole makes progress, but one unlucky
  process never gets its turn.

Your job is to write the two properties that catch them, and to have them
pass the correct locks.

## The locks

As in the mutual exclusion challenge, every lock has a `pc` per process.
`"idle"` means it's not interested and `"cs"` means it's in the critical
section. This time, every **other** value means the process is in the middle
of trying to get in, and each lock has its own names for those states
(`"flag"`, `"wait"`, `"check"`, …).

Every lock comes with fairness: a process that has started trying keeps
taking steps. A process may stay idle forever, though. Nobody has to want the
lock.

## Your task

In `LiveProps.tla`, define:

1. `Trying(p)`: process `p` is neither idle nor in the critical section.
2. `SomeoneEnters`: if any process is trying, then eventually **some** process
   is in the critical section. This is called **deadlock freedom** (it rules
   out livelock too).
3. `EveryoneEnters`: **every** process that's trying eventually gets into the
   critical section. This is called **starvation freedom**.

`verify` runs your properties against Peterson's algorithm (correct), a lock
that deadlocks, a lock that livelocks, and a lock that starves one of three
processes. Deadlock checking is off for these runs, so a deadlocked lock just
stops forever, and only your property can catch it.
