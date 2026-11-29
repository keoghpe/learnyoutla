---- MODULE Buffer ----
\* A producer puts items into a bounded buffer and a consumer takes them out,
\* first in, first out.
EXTENDS Naturals, Sequences

Capacity == 2           \* the buffer holds at most this many items
Items == {"a", "b"}     \* the items the producer can make
MaxItems == 3           \* the producer makes this many items, then stops

VARIABLES buf, produced, consumed

vars == <<buf, produced, consumed>>

TypeOK == /\ buf \in Seq(Items)
          /\ produced \in Seq(Items)
          /\ consumed \in Seq(Items)

Init == /\ buf = <<>>
        /\ produced = <<>>
        /\ consumed = <<>>

\* The producer makes an item and puts it in the buffer.
Put == /\ Len(produced) < MaxItems
       /\ Len(buf) < Capacity
       /\ \E item \in Items :
            /\ buf' = Append(buf, item)
            /\ produced' = Append(produced, item)
       /\ UNCHANGED consumed

\* The consumer takes the oldest item out of the buffer.
Get == /\ buf # <<>>
       /\ consumed' = Append(consumed, Head(buf))
       /\ buf' = Tail(buf)
       /\ UNCHANGED produced

\* Once every item has been produced and consumed, there's nothing left to
\* do. Without this, TLC reports that final state as a deadlock.
Done == /\ Len(consumed) = MaxItems
        /\ UNCHANGED vars

Next == Put \/ Get \/ Done

Spec == Init /\ [][Next]_vars

\* The buffer never holds more than Capacity items.
Bounded == Len(buf) <= Capacity

\* Items come out in the order they went in, and none are lost: what's been
\* consumed, followed by what's still in the buffer, is what was produced.
FIFO == consumed \o buf = produced

====
