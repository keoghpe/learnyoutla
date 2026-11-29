# An unreliable network

Welcome to the capstone. From here on you'll model distributed systems, and
in distributed systems the network is the enemy. Messages get **lost**,
**duplicated** and **reordered**, and a protocol must work anyway.

## Messages as a set

The simplest faithful model of a network is a **set** of messages in flight:

```
VARIABLE msgs
Send(m) == msgs' = msgs \cup {m}
Receive(m) == m \in msgs /\ ...
```

This one modeling choice gives you most of the network's bad behavior for
free:

- **Reordering**: a set has no order, so any message in it can be received
  next.
- **Duplication**: if receiving doesn't remove the message, it can be
  received again and again.
- **Loss**: add an action that removes a message, `msgs' = msgs \ {m}`.

Messages are usually records, like
`[type |-> "data", seq |-> 3, val |-> "hi"]`.

## Constants that are sequences

Config files can't write sequences, so you give a constant a value by
**substitution** instead. Define an operator in a module that extends yours,
then point the constant at it:

```
---- MODULE Test ----
EXTENDS Network
TestInput == <<"a", "b", "a">>
====
```

```
CONSTANT Input <- TestInput
```

The starter folder has this `Test.tla`/`Test.cfg` pair. Run it with
`learnyoutla run Test.tla`.

## Your task

A sender must deliver the sequence `Input` to a receiver, in order, exactly
once each, over a network that loses, duplicates and reorders messages.
You'll model the classic solution, **stop-and-wait with sequence numbers**:

- The sender works on one position, `sendSeq`, at a time. It sends
  `DataMsg(sendSeq)` as often as it likes (that's how it retries).
- The receiver gets data messages in any order. It delivers a message's value
  (appending it to `output`) **only** if it's the next one it needs. It
  acknowledges **every** data message it gets with `AckMsg(seq)`, even old
  ones, because the earlier ack might have been lost.
- When the sender gets the ack for `sendSeq`, it moves on to `sendSeq + 1`.

In `Network.tla`, define:

1. `TypeOK`, and `Init`: an empty network, `sendSeq = 1` and an empty
   `output`.
2. `Send`: if there's something left to send, put `DataMsg(sendSeq)` in the
   network.
3. `Receive(i)`: if `DataMsg(i)` is in the network, deliver it if it's next,
   and add `AckMsg(i)` to the network. Don't remove the data message.
4. `GetAck(i)`: if `AckMsg(i)` is in the network and `i = sendSeq`, move on.
5. `Lose(m)`: remove any message `m` from the network.
6. `Done`: once the sender is past the end of `Input`, stutter. Then `Next`
   and `Spec`.
7. `Safety`: `output` is always a prefix of `Input` (use `SubSeq`).
8. `Delivered`: eventually `output = Input`.
9. `FairSpec`: `Spec` plus the fairness that makes `Delivered` hold. The
   sender keeps retrying. A message that's sent again and again is
   eventually received. But the network may lose messages as often as it
   likes, so don't make `Lose` fair.

`verify` checks safety and liveness with two different inputs. It also
checks that loss is possible, and runs your `Safety` against a receiver that
delivers duplicates.

## Background

Stop-and-wait with sequence numbers is a close relative of the **alternating
bit protocol** (Bartlett, Scantlebury and Wilkinson, 1969), which needs only
one bit of sequence number. Modeling the network as a set of messages is the
standard TLA+ approach, used in most of Lamport's distributed specs.
