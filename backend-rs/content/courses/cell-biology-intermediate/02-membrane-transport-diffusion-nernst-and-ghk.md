
# Membrane transport: diffusion, Nernst and GHK

Solutes cross membranes by **passive** routes (down their electrochemical
gradient) or **active** routes (pumping uphill at ATP cost).

```mermaid
flowchart TB
  TRANS["Membrane transport"] --> PASS["Passive (no ATP)"]
  TRANS --> ACT["Active (uses energy)"]
  PASS --> SIMP["Simple diffusion"]
  PASS --> FAC["Facilitated: channels / carriers"]
  ACT --> PRIM["Primary: Na/K-ATPase"]
  ACT --> SEC["Secondary: symport / antiport"]
```

**Carrier-mediated** facilitated diffusion saturates because carriers are
finite, following the same hyperbolic law as enzymes — flux rises then plateaus:

```plot
{"title": "Carrier-mediated transport saturates", "xLabel": "[solute] (relative)", "yLabel": "flux", "xRange": [0, 10], "yRange": [0, 9], "grid": true, "functions": [{"expr": "8*x/(2+x)", "label": "Jmax[S]/(Kt+[S])", "color": "#16a34a"}]}
```

For an ion, the **equilibrium potential** at which the electrical force balances
the concentration gradient is the **Nernst equation**:

$$E_{ion} = \frac{RT}{zF}\ln\frac{[\text{ion}]_{out}}{[\text{ion}]_{in}}.$$

The resting membrane potential, set by several permeant ions at once, follows
the **Goldman–Hodgkin–Katz** equation weighting each ion by its permeability.
The **Na⁺/K⁺-ATPase** maintains the gradients, exporting 3 Na⁺ for every 2 K⁺
per ATP, and powers **secondary active transport** (e.g. the SGLT1 glucose
symporter riding the Na⁺ gradient).

**Next:** the cytoskeleton and the motors that walk on it.
