```
Send == /\ sendSeq <= N
        /\ msgs' = msgs \cup {DataMsg(sendSeq)}
        /\ UNCHANGED <<sendSeq, output>>

Lose(m) == /\ m \in msgs
           /\ msgs' = msgs \ {m}
           /\ UNCHANGED <<sendSeq, output>>
```

`TypeOK` can say `msgs` is a subset of all the possible messages:
`{DataMsg(i) : i \in 1..N} \cup {AckMsg(i) : i \in 1..N}`.

---

```
Receive(i) == /\ DataMsg(i) \in msgs
              /\ output' = IF i = Len(output) + 1
                             THEN Append(output, Input[i])
                             ELSE output
              /\ msgs' = msgs \cup {AckMsg(i)}
              /\ UNCHANGED sendSeq
```

`Next` uses `\E i \in 1..N` for `Receive` and `GetAck`, and
`\E m \in msgs` for `Lose`.

`Safety == output = SubSeq(Input, 1, Len(output))`

---

Weak fairness on `Receive` isn't enough, because `Lose` keeps disabling it.
You need strong fairness, **per message**, so that one message can't
be received over and over while another starves:

```
FairSpec == /\ Spec
            /\ WF_vars(Send)
            /\ \A i \in 1..N : SF_vars(Receive(i)) /\ SF_vars(GetAck(i))
```
