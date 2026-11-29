# Functions, records and tuples

Sets say *which* things exist. **Functions** say what each thing maps to:
which server each process is talking to, how much money each account holds,
what state each node is in. Most variables in real specs are functions.

## Functions

A TLA+ function is like a dictionary whose keys are fixed in advance. Its set
of keys is called its **domain**.

```
sq == [n \in 1..3 |-> n * n]      \* maps 1 to 1, 2 to 4, 3 to 9
sq[2]                             \* 4: apply with square brackets
DOMAIN sq                         \* {1, 2, 3}
```

`|->` is typed as bar, dash, greater-than, and read "maps to".

TLC prints functions like this, using `:>` for "maps to" and `@@` to join
the pieces:

```
(1 :> 1 @@ 2 :> 4 @@ 3 :> 9)
```

Values in TLA+ never change. To get "the same function, but with one value
different", use `EXCEPT`:

```
[sq EXCEPT ![2] = 100]            \* 1 :> 1, 2 :> 100, 3 :> 9
[sq EXCEPT ![2] = @ + 1]          \* @ means "the old value", so 2 :> 5
```

The `!` stands for the function being changed. You'll write `EXCEPT` in
almost every action from the next part onwards.

### Sets of functions

`[S -> T]` is the set of **every** function with domain `S` whose values are
in `T`. `[{"a", "b"} -> {0, 1}]` has four elements, one for each way of
assigning 0 or 1 to `"a"` and `"b"`. This is how you'll say what type a
variable has: `balance \in [Accounts -> Nat]`.

## Records

A record is a function whose domain is a set of strings (its field names),
with a friendlier syntax:

```
alice == [name |-> "Alice", age |-> 30]
alice.age                                \* 30, the same as alice["age"]
[alice EXCEPT !.age = @ + 1]             \* Alice, one year older
[name : {"Alice", "Bob"}, age : 0..120]  \* the set of all such records
```

Note `:` in the set of records versus `|->` in a single record.

## Tuples and sequences

A tuple `<<"x", 7>>` is a function whose domain is `1..n`, so `t[1]` is
`"x"`. Its domain is `1..Len(t)`. A tuple used as a list is called a
**sequence**, and the `Sequences` module gives you operators for it:

| You write    | Meaning                            | Example                       |
|--------------|------------------------------------|-------------------------------|
| `Len(s)`     | length                             | `Len(<<5, 6>>) = 2`           |
| `Append(s, x)` | add `x` at the end               | `Append(<<5>>, 6) = <<5, 6>>` |
| `Head(s)`    | first element                      | `Head(<<5, 6>>) = 5`          |
| `Tail(s)`    | everything but the first element   | `Tail(<<5, 6>>) = <<6>>`      |
| `s \o t`     | concatenation                      | `<<1>> \o <<2>> = <<1, 2>>`   |

Since tuples are just functions on `1..n`, the function you build with
`[i \in 1..2 |-> i * 10]` **is** the tuple `<<10, 20>>`.

## Your task

Open `Funcs.tla` and define:

1. `SquareFn(S)`: the function that maps each number in `S` to its square.
2. `Range(f)`: the set of values that `f` maps to.
3. `Increment(f, k)`: `f`, except that `f[k]` is one bigger. Use `@`.
4. `IsInjective(f)`: no two different keys map to the same value.
5. `Injections(S, T)`: the set of injective functions from `S` to `T`.
6. `Birthday(p)`: the record `p`, with its `age` field one bigger.
7. `Adults(people)`: the records in the set `people` whose `age` is at least 18.
8. `Names(people)`: the set of `name` fields of the records in `people`.
9. `Swap(t)`: the pair `t`, with its two elements swapped.
10. `Reverse(s)`: the sequence `s` backwards. Build it as a function on
    `1..Len(s)`. Which index of `s` belongs at position `i`?

Then run `learnyoutla verify`.
