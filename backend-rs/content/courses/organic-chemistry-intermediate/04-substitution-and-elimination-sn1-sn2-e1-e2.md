
# Substitution and elimination (SN1, SN2, E1, E2)

At an sp³ carbon bearing a leaving group, a nucleophile/base has four competing
pathways:

- **SN2** — one concerted step, backside attack, **inversion** of configuration;
  rate $= k[\text{substrate}][\text{Nu}]$ (second order). Favoured by methyl/1°
  substrates and strong, unhindered nucleophiles in polar aprotic solvents.
- **SN1** — two steps via a carbocation; rate $= k[\text{substrate}]$ (first
  order), racemization. Favoured by 3° substrates, weak nucleophiles, polar
  protic solvents.
- **E2** — concerted anti-periplanar elimination, second order; favoured by
  strong bulky bases. Gives the more substituted (**Zaitsev**) alkene unless a
  bulky base steers to the **Hofmann** product.
- **E1** — stepwise via the same carbocation as SN1.

The trade-off is dramatic: SN2 rate collapses with steric bulk, while SN1 rate
climbs with carbocation stability. Sketching relative SN2 rate against
substitution makes the steric penalty obvious:

```plot
{"title": "Relative SN2 rate falls with substrate substitution", "xLabel": "degree of substitution (methyl→3°)", "yLabel": "relative SN2 rate", "xRange": [0, 4], "yRange": [0, 1.05], "grid": true, "functions": [{"expr": "exp(-1.4*x)", "label": "SN2 rate", "color": "#16a34a"}]}
```

```mermaid
flowchart TB
  S["R-LG + Nu/Base"] --> SN2["SN2: 1°, strong Nu, aprotic — inversion"]
  S --> SN1["SN1: 3°, weak Nu, protic — racemization"]
  S --> E2["E2: strong bulky base — Zaitsev/Hofmann"]
  S --> E1["E1: 3°, heat — via carbocation"]
```

**Next:** building C–C and C–X bonds by adding across pi bonds.
