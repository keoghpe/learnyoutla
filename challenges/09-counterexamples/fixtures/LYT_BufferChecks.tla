---- MODULE LYT_BufferChecks ----
\* The course's own copies of the invariants, so editing yours doesn't help.
EXTENDS Buffer
LYT_Bounded == Len(buf) <= Capacity
LYT_FIFO == consumed \o buf = produced
Ref == INSTANCE LYT_BufferRef
RefSpec == Ref!Spec
\* Stuttering is only allowed once the work is finished.
LYT_NoEarlyDone == [][(UNCHANGED vars) => Len(consumed) = MaxItems]_vars
====
