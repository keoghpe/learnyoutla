# Curriculum

The full course. Each challenge should take 20–40 minutes.

## Part 1 · The math (no state yet)

1. ✅ **Hello, module**: `MODULE`, `EXTENDS`, operator definitions, numbers, booleans, strings, `IF`
2. ✅ **Sets**: literals, `\in`, `\cup`, `\cap`, `\`, `\subseteq`, filter, map, `SUBSET`, `Cardinality`
3. ✅ **Logic and quantifiers**: `/\`, `\/`, `~`, `=>`, bulleted lists, `\A`, `\E`, vacuous truth
4. ✅ **Functions, records and tuples**: `[x \in S |-> e]`, `DOMAIN`, `f[x]`, `EXCEPT`, `[S -> T]`, records, tuples
5. ✅ **LET, CHOOSE and recursion**: local definitions, `CHOOSE`, `RECURSIVE` operators, recursive functions

## Part 2 · State machines

6. ✅ **Your first behavior**: `VARIABLES`, `Init`, `Next`, primed variables, `UNCHANGED`; model a clock
7. ✅ **Invariants and TypeOK**: the first real model check, with exact state counts
8. ✅ **Nondeterminism**: the water-jug puzzle, where you get TLC to find the solution by "breaking" an invariant
9. ✅ **Reading counterexamples**: diagnose and fix a spec from its error trace
10. ✅ **Interleaving**: two processes do `x := x + 1` non-atomically and lose an update
11. ✅ **Break the spec: mutual exclusion**: write the invariant that catches three buggy locks

## Part 3 · PlusCal

12. ✅ **Translating PlusCal**: the algorithm language, and reading the TLA+ it produces
13. ✅ **Processes and labels**: atomicity is defined by labels
14. ✅ **`await`, `either`, `with`**: concurrent bank transfers that must never overdraw

## Part 4 · Liveness

15. ✅ **Temporal operators**: `[]`, `<>`, `~>`, and safety vs liveness
16. ✅ **Fairness**: `WF` vs `SF`, and why a spec without fairness may "do nothing forever"
17. ✅ **Break the spec: deadlock, livelock, starvation**

## Part 5 · Capstone: distributed systems

18. ✅ **An unreliable network**: messages as a set, with loss, duplication and reordering
19. ✅ **Two-phase commit**: atomic commitment, then coordinator crashes
20. ✅ **Raft log replication (simplified)**: leader election plus log matching, checked under failures

Possible bonus: **Refinement**, which proves your Raft spec implements a simple key-value store spec.
