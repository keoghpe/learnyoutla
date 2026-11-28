# Sets

Sets are the most important data structure in TLA+. Later you'll describe
"all the messages in flight", "every server that has voted" or "the states
a process might be in" as sets, so it pays to be fluent with them now.

A set is an unordered collection with no duplicates:

```
{1, 2, 3}            \* a set literal
{3, 1, 2, 2}         \* the same set: order and duplicates don't matter
{}                   \* the empty set
1..5                 \* the integers from 1 to 5: {1, 2, 3, 4, 5}
{"red", "green"}     \* sets can hold strings, sets, anything
```

## Operators

| You write         | Meaning                                  | Math |
|-------------------|------------------------------------------|------|
| `x \in S`         | x is an element of S                     | ∈    |
| `x \notin S`      | x is not an element of S                 | ∉    |
| `A \cup B`        | union: in A or B (or both)               | ∪    |
| `A \cap B`        | intersection: in both A and B            | ∩    |
| `A \ B`           | difference: in A but not in B            | ∖    |
| `A \subseteq B`   | every element of A is also in B          | ⊆    |
| `SUBSET S`        | the set of all subsets of S (power set)  | 𝒫    |

Set **size** comes from the `FiniteSets` module: `Cardinality({4, 5, 6}) = 3`.
Add it to your `EXTENDS` line to use it.

## Building sets from other sets

The two most useful constructions are **filter** and **map**.

**Filter** keeps the elements of a set that satisfy a condition:

```
{x \in 1..10 : x > 7}       \* {8, 9, 10}
```

Read it as "the set of x in 1..10 such that x > 7".

**Map** applies an expression to every element:

```
{x + 100 : x \in {1, 2, 3}}  \* {101, 102, 103}
{x % 2 : x \in 1..10}        \* {0, 1}: duplicates collapse
```

Read it as "the set of x + 100 for x in {1, 2, 3}".

Don't mix them up. Filter has `\in` **before** the colon, and map has it
**after**.

## Your task

Open `Sets.tla` and define:

1. `Digits`: the set of numbers 0 through 9.
2. `Evens(S)`: the elements of `S` that are even.
3. `Squares(S)`: the square of every element of `S`.
4. `InBoth(A, B)`: elements in both `A` and `B`.
5. `OnlyInA(A, B)`: elements in `A` but not in `B`.
6. `IsSubset(A, B)`: `TRUE` if every element of `A` is in `B`.
7. `Size(S)`: the number of elements in `S`.
8. `SubsetsOfSize(S, k)`: all subsets of `S` with exactly `k` elements.
   For example, `SubsetsOfSize({1, 2, 3}, 2) = {{1, 2}, {1, 3}, {2, 3}}`.

Then run `learnyoutla verify`.
