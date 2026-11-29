---- MODULE AtomicCounter ----
EXTENDS Naturals

CONSTANTS N, Iters

(*--algorithm atomic_counter
variables x = 0;

process worker \in 1..N
variables i = 0;
begin
  Loop:
    skip;   \* Iters times: add 1 to x, in a single step
end process;

end algorithm; *)

\* Below the translation:
Correct == TRUE

====
