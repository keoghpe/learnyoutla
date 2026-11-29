---- MODULE LYT_NetChecks ----
EXTENDS Network
LYT_Input == <<"a", "b", "a">>
LYT_Short == <<"x", "y">>
LYT_Safety == output = SubSeq(Input, 1, Len(output))
\* Expected to be violated: delivery can finish, and messages can be lost.
LYT_NotDelivered == output # Input
LYT_NeverLoses == [][msgs \subseteq msgs']_vars
====
