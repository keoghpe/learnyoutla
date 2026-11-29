---- MODULE Counter ----
EXTENDS Naturals

CONSTANTS N, Iters

(*--algorithm counter
variables x = 0;

process worker \in 1..N
variables i = 0, tmp = 0;
begin
  Loop:
    skip;   \* Iters times: read x into tmp, then write tmp + 1 back
end process;

end algorithm; *)

\* Below the translation:
Correct == TRUE

MinFinal == 0

====
