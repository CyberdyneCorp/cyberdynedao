
# Enzymes and catalysis

**Enzymes** are biological catalysts — mostly proteins, some RNAs (ribozymes) —
that accelerate reactions by factors of $10^6$–$10^{17}$ without being consumed.
They do this by **lowering the activation energy** $E_a$: they stabilise the
high-energy **transition state** more than the substrate, providing a lower
energy path between reactants and products. They do not change the equilibrium,
only the rate at which it is reached.

```mermaid
flowchart LR
  S["Substrate"] -->|"binds active site"| ES["Enzyme–substrate complex"]
  ES -->|"transition state stabilised"| EP["Enzyme–product"]
  EP --> P["Product + free enzyme"]
```

Catalysis exploits **specificity**: the active site is shaped to bind a
particular substrate (**induced fit**, not a rigid lock and key) and positions
catalytic residues, metal ions or coenzymes (NAD⁺, FAD, coenzyme A, vitamins)
precisely. Mechanisms include acid–base catalysis, covalent catalysis and
metal-ion catalysis.

Because $E_a$ sits in the exponent of the Arrhenius law $k = A\,e^{-E_a/RT}$,
lowering it multiplies the rate dramatically. The rate's exponential rise with
temperature (before denaturation) illustrates this sensitivity:

```plot
{"title": "Arrhenius: relative rate vs temperature", "xLabel": "temperature (a.u.)", "yLabel": "relative rate k", "xRange": [0, 10], "yRange": [0, 25], "grid": true, "functions": [{"expr": "exp(0.3*x)", "label": "k ∝ exp(–Ea/RT)", "color": "#2563eb"}]}
```

**Next:** quantifying enzyme behaviour with Michaelis–Menten kinetics.
