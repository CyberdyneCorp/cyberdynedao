
# Antigen-antibody binding and affinity

Antibody-antigen recognition is a reversible bimolecular reaction:
$\text{Ab} + \text{Ag} \rightleftharpoons \text{Ab\!-\!Ag}$. At equilibrium the
**dissociation constant** is

$$K_d = \frac{[\text{Ab}][\text{Ag}]}{[\text{Ab\!-\!Ag}]} = \frac{k_{off}}{k_{on}}$$

A small $K_d$ (nanomolar or below) means **high affinity**. The fraction of
antibody bound is $\theta = [\text{Ag}]/([\text{Ag}] + K_d)$, so $K_d$ equals the
free-antigen concentration giving half-maximal binding.

```mermaid
flowchart LR
  FREE["Free Ab + Ag"] -->|kon| BOUND["Ab-Ag complex"]
  BOUND -->|koff| FREE
  BOUND --> KD["Kd = koff/kon; avidity > affinity for multivalent"]
```

Methods to measure this: **surface plasmon resonance (SPR, Biacore)** records
real-time $k_{on}$ and $k_{off}$; **isothermal titration calorimetry** gives
thermodynamics; equilibrium **ELISA** gives apparent $K_d$. **Affinity
maturation** in germinal centres lowers $K_d$ over a response by selecting
better-mutated clones.

A higher-affinity antibody saturates at lower antigen than a lower-affinity one;
the binding hyperbola shifts left as $K_d$ falls:

```plot
{"title": "Binding hyperbola (Michaelis-Menten form)", "xLabel": "free antigen (relative)", "yLabel": "bound antibody (relative)", "xRange": [0, 10], "yRange": [0, 9], "grid": true, "functions": [{"expr": "8*x/(2+x)", "label": "Bmax*[Ag]/(Kd+[Ag])", "color": "#dc2626"}]}
```

**Next:** how T cells see antigen via MHC.
