
# Fluids in motion: flow and circulation

When fluids move, two ideas dominate. **Continuity** conserves volume flow:
$A_1 v_1 = A_2 v_2$, so a fluid speeds up through a constriction. **Bernoulli's
principle** trades pressure for speed along a streamline,
$P + \tfrac{1}{2}\rho v^2 + \rho g h = \text{const}$, the basis for a partially
blocked artery showing a local pressure drop.

For the small, slow vessels of the body, viscosity rules. **Poiseuille's law**
gives the flow through a tube,
$$Q = \frac{\pi r^4 \Delta P}{8 \eta L},$$
where the **fourth power of radius** is decisive: halving a vessel's radius cuts
flow 16-fold. This is why arterioles, by slightly dilating or constricting,
control the body's blood distribution so powerfully.

```plot
{"title": "Poiseuille flow vs vessel radius (radius^4 law)", "xLabel": "radius (relative)", "yLabel": "flow Q (relative)", "xRange": [0, 2], "yRange": [0, 16], "grid": true, "functions": [{"expr": "x^4", "label": "Q ∝ r^4", "color": "#dc2626"}]}
```

The explosive rise with radius is what makes vascular tone such an effective
control knob.

**Next:** the master concept of thermal energy, $k_B T$.
