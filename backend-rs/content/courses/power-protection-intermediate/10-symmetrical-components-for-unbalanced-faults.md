# Symmetrical components for unbalanced faults

A balanced three-phase fault can be solved on one phase. But LG, LL and LLG
faults are **unbalanced** — the phases are no longer symmetric, and a single-phase
model breaks down. **Symmetrical components** (Fortescue) rescue us by splitting
*any* set of three unbalanced phasors into three **balanced** sets:

- **Positive sequence** (1) — balanced, normal a-b-c rotation (what flows in
  healthy operation).
- **Negative sequence** (2) — balanced, *reversed* rotation (appears under
  unbalance; overheats machines).
- **Zero sequence** (0) — three in-phase phasors (the path through **ground** /
  neutral).

Each sequence has its own network with its own impedance $Z_1, Z_2, Z_0$. The
beauty is that the three sequence networks are **decoupled**, and a given fault
type simply **connects them** in a fixed pattern:

- **3φ:** positive only → $I = \dfrac{V}{Z_1}$.
- **LG:** the three networks in **series** → $I = \dfrac{3V}{Z_1 + Z_2 + Z_0}$.
- **LL:** positive and negative in series → $I = \dfrac{\sqrt3\,V}{Z_1 + Z_2}$.

```mermaid
flowchart TB
  V["pre-fault voltage source"]
  V --> Z1["positive-seq Z1"]
  Z1 --> Z2["negative-seq Z2"]
  Z2 --> Z0["zero-seq Z0"]
  Z0 --> G["ground (LG fault: series connection)"]
```

The **zero-sequence** path exists only when there is a connection to ground, which
is exactly why ground faults are detected by summing the three phase currents
(the **residual** $3I_0$) — the basis of **earth-fault relays**. Negative-sequence
relays likewise catch unbalance that phase-overcurrent relays miss. Symmetrical
components are the analytical engine behind every distance and ground relay in the
Advanced course.

**Next:** test what you've learned.
