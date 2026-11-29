# Raft log replication (simplified)

The final challenge. **Raft** is the consensus protocol behind etcd,
Consul, CockroachDB and many other systems. It keeps a replicated log
consistent across servers that crash, restart and lose messages. Its authors
specified it in TLA+, and that spec has found real bugs in real
implementations.

`Raft.tla` is a simplified Raft. Your job is to state its safety properties,
find the holes in it with TLC, and fix them.

## Raft in five paragraphs

**Terms.** Time is divided into numbered **terms**. Each term has at most one
**leader**. Every server stores the latest term it knows of, `currentTerm`.

**Elections.** A follower that hears nothing from a leader **times out**,
moves to the next term, becomes a **candidate** and votes for itself. Other
servers vote for at most one candidate per term (`votedFor`). A candidate
with votes from a **majority** becomes leader.

**Log replication.** Clients send commands to the leader, which appends them
to its **log**. Each entry is tagged with the term it was created in. The
leader copies entries to followers. A follower accepts the entry at index `i`
only if its log matches the leader's at `i - 1`. That's the **consistency
check**. If the follower has a different entry at `i`, the leader's entry
replaces it, along with everything after.

**Commitment.** Once an entry is stored on a majority, the leader may mark it
**committed**, and a committed entry must never be lost or changed. It's the
whole point of the protocol.

**Up-to-date voting.** A server only votes for a candidate whose log is at
least as **up to date** as its own: the candidate's last entry has a later
term, or the same last term and the log is at least as long. Every majority
overlaps every other majority, so this guarantees a new leader has every
committed entry.

## The simplifications

To keep the model small, a request and its reply happen in **one atomic
step**: a voter reads the candidate's state directly, and so on. A lost
message is a step that doesn't happen. Entries store only their term. The
ghost variable `committed` records every `<<index, term>>` a leader has
committed, so you can state properties about it. `Restart(s)` crashes and
restarts a server, which loses its role and votes but keeps its term, vote
and log (Raft writes those to disk). `MaxTerm` and `MaxLogLen` bound the model
so TLC can explore all of it.

## Your task

1. Define three safety properties at the bottom of `Raft.tla`:
   - `ElectionSafety`: two different servers are never both leader **in the
     same term**. (Leaders of different terms can coexist, briefly.)
   - `LogMatching`: if two logs have the same term at the same index, they're
     identical up to that index.
   - `CommittedAgree`: no two different entries are ever committed at the
     same index.

2. Run TLC (`learnyoutla run`) and find the holes in the spec. There are
   three `TODO`s:
   - `LogOk(c, v)`: the up-to-date check for voting.
   - The consistency check in `AppendEntry`.
   - The commit rule in `Commit`. Counting replicas isn't quite enough.
     With `MaxTerm = 3` TLC can't find the problem, so try 4.

   Fix each one, guided by the traces.

Don't add or rename variables or actions. `verify` checks your fixed Raft
with terms up to 3 and up to 4, checks that leaders, commits, re-elections
and log repairs can all actually happen, and runs your properties against
four broken Rafts. Some of these runs take a while, so `verify` takes about a
minute.

When it passes, you've modeled a real distributed protocol, found its
classic bugs yourself, and proved (for this model size) that the fix works.
Congratulations!

## Background

Raft was introduced by Diego Ongaro and John Ousterhout in *In Search of an
Understandable Consensus Algorithm* (2014, https://raft.github.io/raft.pdf).
The commit-rule bug is the scenario in that paper's Figure 8. Ongaro's PhD
thesis includes a complete TLA+ spec of Raft. It's the natural next step
after this simplified one.
