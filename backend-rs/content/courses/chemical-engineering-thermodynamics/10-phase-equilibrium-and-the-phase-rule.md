# Phase equilibrium and the phase rule

Separations - distillation, absorption, extraction - all rely on how a
mixture distributes itself between **phases** at equilibrium. Two questions
frame the topic: *what is the condition for equilibrium*, and *how many
variables am I free to set*.

The **condition for phase equilibrium** is that temperature, pressure, and
the **fugacity of every component** are equal in all phases:

```text
At equilibrium between vapor (V) and liquid (L):

T_V = T_L,   P_V = P_L,   and for every species i:
f_i(V) = f_i(L)

Equal fugacity is what drives mass transfer to a halt.
```

The bookkeeping of freedom is the **Gibbs phase rule**. It counts the
**degrees of freedom** F - the number of intensive variables (T, P,
compositions) you can independently fix:

```text
F = C - P + 2

C = number of components
P = number of phases present
2 = temperature and pressure

Example - pure water (C = 1):
  1 phase (liquid):        F = 1 - 1 + 2 = 2  (set T and P freely)
  2 phases (liq + vapor):  F = 1 - 2 + 2 = 1  (boiling line: fix T, P follows)
  3 phases (triple point): F = 1 - 3 + 2 = 0  (fixed, invariant point)
```

For a **binary** mixture (C = 2) with vapor and liquid present, F = 2: fix
temperature and pressure and the compositions of both phases are
determined - the basis of a Txy or Pxy diagram. This is why a
two-component vapor-liquid system has a well-defined bubble and dew line.

```mermaid
graph TD
    MIX["Multicomponent mixture"] --> COND["Equilibrium condition"]
    COND --> TEQ["T equal in all phases"]
    COND --> PEQ["P equal in all phases"]
    COND --> FEQ["Fugacity equal per component"]
    MIX --> RULE["Phase rule F equals C minus P plus 2"]
    RULE --> DOF["Degrees of freedom to fix"]
```

Remember: equilibrium means **equal fugacity** for every species across
phases, and the **phase rule** F = C - P + 2 tells you how many conditions
you get to choose before the rest are locked in.
