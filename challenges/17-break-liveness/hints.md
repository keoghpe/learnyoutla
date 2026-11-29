`Trying(p) == pc[p] \notin {"idle", "cs"}`

Both properties use "leads to", `~>`, because they're about what happens
**whenever** someone tries. Something like `<>(\E p \in Procs : pc[p] = "cs")`
isn't enough. It's false for a correct lock that nobody ever uses, and one
entry early on says nothing about processes that try later.

---

`SomeoneEnters` has an `\E` on each side of the `~>`:

```
SomeoneEnters == (\E p \in Procs : Trying(p)) ~> (\E p \in Procs : pc[p] = "cs")
```

---

`EveryoneEnters` puts the `\A` outside, so each process gets its own
"leads to":

```
EveryoneEnters == \A p \in Procs : Trying(p) ~> (pc[p] = "cs")
```
