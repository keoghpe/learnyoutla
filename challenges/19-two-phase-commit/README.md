# Two-phase commit

A transaction touches several databases, and they must all **commit** or all
**abort**. It's never acceptable for some to commit and others to abort.
**Two-phase commit** is the classic protocol for this, and modeling it shows
both why it works and where it fails.

## The protocol

There's one **transaction manager** (TM) and a set `RM` of **resource
managers** (the databases).

1. Each RM, while `"working"` on the transaction, may decide it can't
   commit and **abort on its own**. Or it can **prepare**: promise that it's
   able to commit, and send a `Prepared` message to the TM. A prepared RM
   has given up the right to abort on its own. It must wait for the TM.
2. The TM collects `Prepared` messages. If **every** RM has prepared, it may
   send `Commit`. At any point before that, it may instead send `Abort`.
3. RMs act on whichever decision message they receive.

Messages go in a set `msgs` and are never removed. The protocol doesn't care
about loss or duplication here. (Lost messages would be resent, and receiving
a decision twice is harmless.) The messages are records:

```
[type |-> "Prepared", rm |-> r]
[type |-> "Commit"]
[type |-> "Abort"]
```

## Refinement: checking against the problem itself

How do you know a protocol is correct? One powerful answer is to write a
second, much simpler spec that describes **what** must happen, not how, and
check that the protocol **implements** it.

The abstract spec for this problem talks only about `rmState`. An RM can go
from working to prepared. A prepared RM can commit if every RM is prepared or
committed. A working or prepared RM can abort if nobody has committed. That's
all. There are no messages and no TM.

Your protocol implements it if every behavior of your protocol, looking only
at `rmState`, is a behavior the abstract spec allows. TLC checks this when
you list the abstract spec as a `PROPERTY`:

```
TC == INSTANCE TCommit
SPECIFICATION Spec
PROPERTY TC!TCSpec
```

This is **refinement**, and it's how large TLA+ specs are built: each layer
is checked against the simpler one above it. `verify` checks your protocol
against the abstract spec this way.

## Your task

`TwoPhase.tla` has the variables and the message set. Define:

1. `TypeOK`: RMs are `"working"`, `"prepared"`, `"committed"` or
   `"aborted"`; the TM is `"init"`, `"done"` or `"crashed"`; `tmPrepared`
   is a subset of `RM`; `msgs` is a subset of `Messages`.
2. `Init`, and the seven actions: `TMRcvPrepared(r)`, `TMCommit`, `TMAbort`,
   `RMPrepare(r)`, `RMChooseToAbort(r)`, `RMRcvCommitMsg(r)` and
   `RMRcvAbortMsg(r)`. Then `Next` and `Spec`.
3. `Consistent`: no RM has committed while another has aborted.
4. `AllDecide`: eventually every RM has committed or aborted.
5. `FairSpec`: `Spec` plus enough fairness that `AllDecide` holds. Don't make
   an RM's choice to prepare or abort fair. The TM's decision and message
   delivery, on the other hand, should happen.

Then break it:

6. `TMCrash`: while still in `"init"`, the TM crashes, and its state
   becomes `"crashed"` for good.
7. `CrashSpec`: like `Spec`, but every step is a `Next` step or a `TMCrash`
   step. `CrashFairSpec`: `CrashSpec` with the same fairness as `FairSpec`.

`verify` checks that crashes never make the RMs inconsistent, but that they
can leave prepared RMs waiting **forever**. Two-phase commit is a
**blocking** protocol: if the coordinator dies at the wrong moment, prepared
participants can't decide. Real systems fix this with timeouts and recovery,
or with consensus protocols like Paxos and Raft, which is the next
challenge.

## Background

This challenge follows Leslie Lamport's `TCommit` and `TwoPhase` specs from
his TLA+ Video Course, and the paper *Consensus on Transaction Commit* by Jim
Gray and Leslie Lamport (2006). The paper goes on to fix two-phase commit's
blocking problem with Paxos.
