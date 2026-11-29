---- MODULE Network ----
EXTENDS Naturals, Sequences

CONSTANT Input          \* the sequence of values the sender must deliver

VARIABLES msgs,         \* the set of messages in the network
          sendSeq,      \* the position in Input the sender is working on
          output        \* what the receiver has delivered so far

vars == <<msgs, sendSeq, output>>

N == Len(Input)

DataMsg(i) == [type |-> "data", seq |-> i, val |-> Input[i]]
AckMsg(i) == [type |-> "ack", seq |-> i]

TypeOK == TRUE

Init == FALSE

\* Send, Receive(i), GetAck(i), Lose(m) and Done go here.

Next == FALSE

Spec == Init /\ [][Next]_vars

FairSpec == Spec

Safety == TRUE

Delivered == TRUE

====
