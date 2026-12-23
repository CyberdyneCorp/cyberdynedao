
# Chemical equilibrium

Most reactions are **reversible** and settle to a **dynamic equilibrium** where
forward and reverse rates are equal — concentrations stop changing but reactions
continue. For $a\,A + b\,B \rightleftharpoons c\,C + d\,D$:

$$K_c = \frac{[C]^c [D]^d}{[A]^a [B]^b}$$

A large $K$ favours products; a small $K$ favours reactants. The **reaction
quotient** $Q$ uses current (non-equilibrium) concentrations: if $Q < K$ the
reaction proceeds forward, if $Q > K$ it reverses.

```mermaid
flowchart LR
  Q{"compare Q to K"}
  Q -->|Q < K| F["shift forward (make products)"]
  Q -->|Q = K| E["at equilibrium"]
  Q -->|Q > K| R["shift reverse (make reactants)"]
```

**Le Chatelier's principle**: a system at equilibrium responds to a stress
(concentration, pressure, temperature) by shifting to partially offset it. Adding
reactant pushes forward; compressing a gas mixture favours the side with fewer
moles; heating shifts an endothermic reaction forward.

As you add reactant, the equilibrium amount of product climbs toward a plateau —
a saturating response:

```plot
{"title": "Product at equilibrium vs added reactant", "xLabel": "added reactant (arb.)", "yLabel": "product at equilibrium", "xRange": [0, 10], "yRange": [0, 9], "grid": true, "functions": [{"expr": "8*x/(2+x)", "label": "equilibrium product", "color": "#2563eb"}]}
```

$K$ links to thermodynamics via $\Delta G° = -RT \ln K$.

**Next:** the most important equilibrium in water — acids and bases.
