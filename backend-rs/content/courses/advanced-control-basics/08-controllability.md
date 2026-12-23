# Controllability

Before we can *move* a system's eigenvalues with feedback, the input must
actually be able to influence every state. A system is **controllable** if, for
any initial state $\mathbf{x}(0)$ and any target state, some finite input
$\mathbf{u}(t)$ drives the state from one to the other in finite time.

**The test (Kalman rank condition).** Build the **controllability matrix**

$$\mathcal{C} = \big[\, B \;\; AB \;\; A^2B \;\; \cdots \;\; A^{n-1}B \,\big].$$

The system is controllable **iff** $\operatorname{rank}(\mathcal{C}) = n$ (full
row rank).

```mermaid
flowchart LR
  AB["B, AB, A^2 B, ... A^(n-1) B"] --> RK{"rank = n ?"}
  RK -- yes --> OK["controllable: poles freely placeable"]
  RK -- no --> NO["uncontrollable mode: cannot be moved by u"]
```

**Intuition.** Stacking $B, AB, A^2B, \dots$ explores the directions the input
can push the state into directly and through the dynamics. If those directions
fail to span all of $\mathbb{R}^n$, some combination of states is an
**uncontrollable mode** — the input cannot affect it at all. If that mode is also
unstable, the system is unstabilisable and no state feedback can save it.

Controllability is **structural**: it depends only on the pair $(A, B)$, not on
the specific input you choose. It is the precondition that makes arbitrary
**pole placement** possible.

**Next:** the dual question — can we see the state? Observability.
