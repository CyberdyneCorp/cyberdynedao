
# Chemical kinetics

Kinetics studies **reaction rate** and **mechanism** — distinct from
thermodynamics, which only says whether a reaction *can* happen. The **rate law**
relates rate to concentrations:

$$\text{rate} = k\,[A]^m[B]^n$$

where $m, n$ are the **reaction orders** (found experimentally, not from
coefficients) and $k$ is the **rate constant**. A first-order reaction decays
exponentially with a constant **half-life** $t_{1/2} = \ln 2 / k$:

$$[A]_t = [A]_0\,e^{-kt}$$

```plot
{"title": "First-order decay of reactant concentration", "xLabel": "time (s)", "yLabel": "[A] / [A]_0", "xRange": [0, 10], "yRange": [0, 1], "grid": true, "functions": [{"expr": "exp(-0.5*x)", "label": "first-order decay", "color": "#2563eb"}]}
```

Rate constants rise with temperature via the **Arrhenius equation**:

$$k = A\,e^{-E_a / RT}$$

where $E_a$ is the **activation energy** — the barrier of the transition state.
A **catalyst** lowers $E_a$ by providing an alternative pathway, speeding both
directions without being consumed.

```mermaid
flowchart LR
  R["reactants"] -->|climb E_a| TS["transition state"]
  TS -->|release| P["products"]
  CAT["catalyst"] -.->|lowers E_a| TS
```

The exponential dependence means a modest temperature increase can multiply the
rate — the rule of thumb that rate roughly doubles per 10 K.

**Next:** reactions that move electrons through a wire.
