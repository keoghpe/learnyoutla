---- MODULE LYT_EagerReceiver ----
\* Broken: the receiver delivers every data message it gets, even duplicates
\* and old ones.
EXTENDS Naturals, Sequences
CONSTANT Input
VARIABLES msgs, sendSeq, output
vars == <<msgs, sendSeq, output>>
LYT_Input == <<"a", "b">>
N == Len(Input)
Data(i) == [type |-> "data", seq |-> i, val |-> Input[i]]
Ack(i) == [type |-> "ack", seq |-> i]
Init == msgs = {} /\ sendSeq = 1 /\ output = <<>>
Next == \/ sendSeq <= N /\ msgs' = msgs \cup {Data(sendSeq)} /\ UNCHANGED <<sendSeq, output>>
        \/ \E i \in 1..N : /\ Data(i) \in msgs /\ Len(output) < 3
                           /\ output' = Append(output, Input[i]) /\ msgs' = msgs \cup {Ack(i)}
                           /\ UNCHANGED sendSeq
        \/ \E i \in 1..N : Ack(i) \in msgs /\ i = sendSeq /\ sendSeq' = sendSeq + 1 /\ UNCHANGED <<msgs, output>>
L == INSTANCE Network
Safety == L!Safety
====
