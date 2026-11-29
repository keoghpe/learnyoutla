---- MODULE Counter ----
EXTENDS Naturals

CONSTANTS N, Iters

(*--algorithm counter
variables x = 0;

process worker \in 1..N
variables i = 0, tmp = 0;
begin
  Loop:
    while i < Iters do
      Read:
        tmp := x;
      Write:
        x := tmp + 1;
        i := i + 1;
    end while;
end process;

end algorithm; *)

Correct == (\A p \in 1..N : pc[p] = "Done") => x = N * Iters

\* Found with TLC: "Done => x >= 2" holds, but "Done => x >= 3" is violated.
MinFinal == 2

====
