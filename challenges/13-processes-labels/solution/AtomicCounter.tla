---- MODULE AtomicCounter ----
EXTENDS Naturals

CONSTANTS N, Iters

(*--algorithm atomic_counter
variables x = 0;

process worker \in 1..N
variables i = 0;
begin
  Loop:
    while i < Iters do
      Incr:
        x := x + 1;
        i := i + 1;
    end while;
end process;

end algorithm; *)

Correct == (\A p \in 1..N : pc[p] = "Done") => x = N * Iters

====
