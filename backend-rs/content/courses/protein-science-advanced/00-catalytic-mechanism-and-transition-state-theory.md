
# Catalytic mechanism and transition-state theory

Enzymes achieve rate enhancements of $10^{6}$ to $10^{17}$ by stabilising the
reaction's **transition state** more than the ground state. By **transition-state
theory**, the rate depends exponentially on the activation free energy:
$k \propto \exp(-\Delta G^{\ddagger}/RT)$, so lowering $\Delta G^{\ddagger}$ by a
few tens of kJ/mol buys enormous speed-up. Linus Pauling framed catalysis as
**preferential binding of the transition state**.

Catalytic strategies include **general acid-base catalysis** (e.g. His shuttling
protons), **covalent catalysis** (a transient enzyme-substrate covalent
intermediate, as in serine proteases via the Ser-His-Asp **catalytic triad**),
**metal-ion catalysis**, and **proximity and orientation** effects that pay the
entropic cost of aligning reactants.

```mermaid
flowchart LR
  GS["Ground state E+S"] --> TS["Transition state (stabilised)"]
  TS --> PR["Products E+P"]
  TS --> STRAT["Acid-base / covalent / metal / proximity"]
```

Catalysis is best seen as lowering the barrier on a free-energy reaction
coordinate; the catalysed path peaks lower than the uncatalysed one:

```plot
{"title": "Reaction free-energy profile", "xLabel": "reaction coordinate", "yLabel": "free energy", "xRange": [0, 10], "yRange": [0, 10], "grid": true, "functions": [{"expr": "8*exp(-(x-5)^2)", "label": "uncatalysed", "color": "#dc2626"}, {"expr": "4*exp(-(x-5)^2)", "label": "enzyme-catalysed", "color": "#16a34a"}]}
```

**Next:** how we determine and predict protein structures.
