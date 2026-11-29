---- MODULE Raft ----
\* A simplified Raft: leader election and log replication.
\*
\* Simplifications: a "remote procedure call" is a single atomic step in which
\* one server reads another's state (so lost messages are steps that never
\* happen), log entries hold only their term, and a crash forgets only the
\* server's volatile state.
EXTENDS Naturals, FiniteSets, Sequences

CONSTANTS Servers,      \* e.g. {s1, s2, s3}
          MaxTerm,      \* bound on terms, to keep the model finite
          MaxLogLen     \* bound on log length, likewise

VARIABLES currentTerm,  \* [Servers -> Nat]          persistent
          votedFor,     \* [Servers -> Servers \cup {"none"}]  persistent
          log,          \* [Servers -> Seq(terms)]   persistent
          role,         \* [Servers -> {"follower", "candidate", "leader"}]
          votes,        \* [Servers -> SUBSET Servers]  votes a candidate has
          committed     \* set of <<index, term>> entries that a leader committed

vars == <<currentTerm, votedFor, log, role, votes, committed>>

Quorum(S) == 2 * Cardinality(S) > Cardinality(Servers)

LastTerm(l) == IF l = <<>> THEN 0 ELSE l[Len(l)]

TypeOK == /\ currentTerm \in [Servers -> 0..MaxTerm]
          /\ votedFor \in [Servers -> Servers \cup {"none"}]
          /\ log \in [Servers -> Seq(1..MaxTerm)]
          /\ role \in [Servers -> {"follower", "candidate", "leader"}]
          /\ votes \in [Servers -> SUBSET Servers]
          /\ committed \subseteq (1..MaxLogLen) \X (1..MaxTerm)

Init == /\ currentTerm = [s \in Servers |-> 0]
        /\ votedFor = [s \in Servers |-> "none"]
        /\ log = [s \in Servers |-> <<>>]
        /\ role = [s \in Servers |-> "follower"]
        /\ votes = [s \in Servers |-> {}]
        /\ committed = {}

\* ---- Leader election ----

\* s times out and starts an election in a new term, voting for itself.
Timeout(s) == /\ role[s] \in {"follower", "candidate"}
              /\ currentTerm[s] < MaxTerm
              /\ currentTerm' = [currentTerm EXCEPT ![s] = @ + 1]
              /\ role' = [role EXCEPT ![s] = "candidate"]
              /\ votedFor' = [votedFor EXCEPT ![s] = s]
              /\ votes' = [votes EXCEPT ![s] = {s}]
              /\ UNCHANGED <<log, committed>>

\* c's log is at least as up-to-date as v's: a later last term, or the same
\* last term and at least as long.
LogOk(c, v) == \/ LastTerm(log[c]) > LastTerm(log[v])
               \/ /\ LastTerm(log[c]) = LastTerm(log[v])
                  /\ Len(log[c]) >= Len(log[v])

\* v votes for candidate c.
Vote(v, c) == /\ role[c] = "candidate"
              /\ v # c
              /\ \/ currentTerm[v] < currentTerm[c]
                 \/ /\ currentTerm[v] = currentTerm[c]
                    /\ votedFor[v] \in {"none", c}
              /\ LogOk(c, v)
              /\ currentTerm' = [currentTerm EXCEPT ![v] = currentTerm[c]]
              /\ votedFor' = [votedFor EXCEPT ![v] = c]
              /\ role' = [role EXCEPT ![v] = "follower"]
              /\ votes' = [votes EXCEPT ![c] = @ \cup {v}, ![v] = {}]
              /\ UNCHANGED <<log, committed>>

BecomeLeader(c) == /\ role[c] = "candidate"
                   /\ Quorum(votes[c])
                   /\ role' = [role EXCEPT ![c] = "leader"]
                   /\ UNCHANGED <<currentTerm, votedFor, log, votes, committed>>

\* ---- Log replication ----

\* A client asks leader l to append an entry.
ClientRequest(l) == /\ role[l] = "leader"
                    /\ Len(log[l]) < MaxLogLen
                    /\ log' = [log EXCEPT ![l] = Append(@, currentTerm[l])]
                    /\ UNCHANGED <<currentTerm, votedFor, role, votes, committed>>

\* Leader l sends follower f its entry at index i. f accepts it only if its
\* log matches l's just before i (the consistency check). Accepting it
\* replaces whatever f had at i and after.
AppendEntry(l, f, i) == /\ role[l] = "leader"
                        /\ f # l
                        /\ currentTerm[l] >= currentTerm[f]
                        /\ i \in 1..Len(log[l])
                        /\ i <= Len(log[f]) + 1
                        /\ IF i = 1 THEN TRUE ELSE log[f][i - 1] = log[l][i - 1]
                        /\ IF i > Len(log[f]) THEN TRUE ELSE log[f][i] # log[l][i]
                        /\ log' = [log EXCEPT ![f] = Append(SubSeq(@, 1, i - 1), log[l][i])]
                        /\ currentTerm' = [currentTerm EXCEPT ![f] = currentTerm[l]]
                        /\ votedFor' = [votedFor EXCEPT ![f] = IF currentTerm[l] > currentTerm[f]
                                                              THEN "none" ELSE @]
                        /\ role' = [role EXCEPT ![f] = "follower"]
                        /\ votes' = [votes EXCEPT ![f] = {}]
                        /\ UNCHANGED committed

\* Leader l commits index i (and so everything before it) once a quorum has
\* the entry, but only if the entry is from l's own term.
Commit(l, i) == /\ role[l] = "leader"
                /\ i \in 1..Len(log[l])
                /\ log[l][i] = currentTerm[l]
                /\ Quorum({s \in Servers : Len(log[s]) >= i /\ log[s][i] = log[l][i]})
                /\ committed' = committed \cup {<<j, log[l][j]>> : j \in 1..i}
                /\ UNCHANGED <<currentTerm, votedFor, log, role, votes>>

\* ---- Failures ----

\* s crashes and restarts, forgetting its volatile state.
Restart(s) == /\ role' = [role EXCEPT ![s] = "follower"]
              /\ votes' = [votes EXCEPT ![s] = {}]
              /\ UNCHANGED <<currentTerm, votedFor, log, committed>>

Next == \/ \E s \in Servers : Timeout(s) \/ BecomeLeader(s) \/ ClientRequest(s) \/ Restart(s)
        \/ \E v, c \in Servers : Vote(v, c)
        \/ \E l, f \in Servers, i \in 1..MaxLogLen : AppendEntry(l, f, i) \/ Commit(l, i)

Spec == Init /\ [][Next]_vars

\* ---- Properties ----

ElectionSafety == \A a, b \in Servers :
                    (role[a] = "leader" /\ role[b] = "leader" /\ currentTerm[a] = currentTerm[b]) => a = b

LogMatching == \A a, b \in Servers : \A i \in 1..MaxLogLen :
                 (i <= Len(log[a]) /\ i <= Len(log[b]) /\ log[a][i] = log[b][i])
                   => SubSeq(log[a], 1, i) = SubSeq(log[b], 1, i)

CommittedAgree == \A e1, e2 \in committed : e1[1] = e2[1] => e1[2] = e2[2]

====
