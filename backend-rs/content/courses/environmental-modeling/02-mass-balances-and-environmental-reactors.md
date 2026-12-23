# Mass balances and environmental reactors

Almost every environmental model is a **mass balance** on a defined
**control volume**: what accumulates inside equals what comes in, minus
what goes out, plus or minus what is generated or consumed by reaction.

```text
Accumulation = Inflow - Outflow +/- Reaction

  V dC/dt = Q*C_in - Q*C - k*C*V

  V     = control volume
  Q     = volumetric flow rate
  C_in  = inflow concentration
  C     = concentration in the volume
  k     = first-order reaction rate constant
```

Two idealized **reactor models** bracket real behavior:

- **CSTR (completely mixed)** - the contents are uniform, so the outflow
  concentration equals the concentration everywhere inside. A lake or a
  well-mixed basin.
- **PFR (plug flow)** - fluid moves like a plug with no mixing along the
  flow direction; concentration changes with distance. A long narrow river
  reach or pipe.

At **steady state** the accumulation term is zero. For a CSTR with
first-order decay, setting `dC/dt = 0`:

```text
0 = Q*C_in - Q*C - k*C*V
=>  C = C_in / (1 + k*tau),   tau = V/Q  (hydraulic residence time)

Example: C_in = 10 mg/L, k = 0.5 /h, tau = 4 h
  C = 10 / (1 + 0.5*4) = 10 / 3 = 3.33 mg/L
```

The same species in a **PFR** decays exponentially with residence time,
`C = C_in * exp(-k*tau)`, which for the same numbers gives
`10 * exp(-2) = 1.35 mg/L` - lower, because a plug is never diluted by
already-treated fluid. Choosing the right reactor idealization is the
first modeling decision you make.

```mermaid
graph LR
    IN["Inflow Q Cin"] --> CV["Control volume V"]
    CV --> RXN["Reaction k C V"]
    CV --> OUT["Outflow Q C"]
    ACC["Accumulation V dC dt"] --> CV
    CV --> SS["Steady state dC dt is zero"]
```

Remember: define the control volume, write in minus out plus or minus
reaction, then decide whether the system is better idealized as mixed or
plug flow.
