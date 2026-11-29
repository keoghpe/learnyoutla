---- MODULE Network ----
EXTENDS Naturals, Sequences

CONSTANT Input          \* the sequence of values the sender must deliver

VARIABLES msgs,         \* the set of messages in the network
          sendSeq,      \* the position in Input the sender is working on
          output        \* what the receiver has delivered so far

vars == <<msgs, sendSeq, output>>

N == Len(Input)

Values == {Input[i] : i \in 1..N}

DataMsg(i) == [type |-> "data", seq |-> i, val |-> Input[i]]
AckMsg(i) == [type |-> "ack", seq |-> i]

AllMsgs == {DataMsg(i) : i \in 1..N} \cup {AckMsg(i) : i \in 1..N}

TypeOK == /\ msgs \subseteq AllMsgs
          /\ sendSeq \in 1..(N + 1)
          /\ output \in Seq(Values)

Init == /\ msgs = {}
        /\ sendSeq = 1
        /\ output = <<>>

\* The sender (re)sends the current value. Sending something that's already
\* in the network changes nothing, which is fine: it's just a stutter.
Send == /\ sendSeq <= N
        /\ msgs' = msgs \cup {DataMsg(sendSeq)}
        /\ UNCHANGED <<sendSeq, output>>

\* The receiver gets a data message. It delivers the value only if it's the
\* next one it needs, and it acknowledges every data message it gets. The
\* message stays in the network, so it can be received again (duplication).
Receive(i) == /\ DataMsg(i) \in msgs
              /\ output' = IF i = Len(output) + 1 THEN Append(output, Input[i]) ELSE output
              /\ msgs' = msgs \cup {AckMsg(i)}
              /\ UNCHANGED sendSeq

\* The sender gets the acknowledgement for what it's sending, and moves on.
GetAck(i) == /\ AckMsg(i) \in msgs
             /\ i = sendSeq
             /\ sendSeq' = sendSeq + 1
             /\ UNCHANGED <<msgs, output>>

\* The network loses a message.
Lose(m) == /\ m \in msgs
           /\ msgs' = msgs \ {m}
           /\ UNCHANGED <<sendSeq, output>>

\* Everything has been acknowledged, so there's nothing left to do.
Done == /\ sendSeq > N
        /\ UNCHANGED vars

Next == \/ Send
        \/ \E i \in 1..N : Receive(i) \/ GetAck(i)
        \/ \E m \in msgs : Lose(m)
        \/ Done

Spec == Init /\ [][Next]_vars

\* The sender keeps retrying, and a message that's sent again and again is
\* eventually received: the network is lossy, but not infinitely unlucky.
FairSpec == /\ Spec
            /\ WF_vars(Send)
            /\ \A i \in 1..N : SF_vars(Receive(i)) /\ SF_vars(GetAck(i))

Safety == output = SubSeq(Input, 1, Len(output))

Delivered == <>(output = Input)

====
