
# The mole and stoichiometry

Chemistry is quantitative, and the bridge between the atomic and lab scales is
the **mole**. One mole contains **Avogadro's number** of particles:

$$N_A = 6.022 \times 10^{23}\ \text{mol}^{-1}$$

The **molar mass** $M$ (g/mol) numerically equals the atomic/molecular mass in
unified atomic mass units, so moles $n = m / M$. Concentration in solution is
**molarity** $c = n / V$ (mol/L).

A balanced equation gives the **mole ratios** that link reactants to products.
For ammonia synthesis:

$$\text{N}_2 + 3\,\text{H}_2 \rightarrow 2\,\text{NH}_3$$

one mole of N$_2$ needs three of H$_2$ and yields two of NH$_3$. Stoichiometry
is just unit conversion through these ratios.

```mermaid
flowchart LR
  M["mass (g)"] -->|/ M| MOL1["moles reactant"]
  MOL1 -->|mole ratio| MOL2["moles product"]
  MOL2 -->|x M| MASS2["mass product (g)"]
```

The **limiting reagent** runs out first and caps the yield. Product formed grows
linearly with the limiting reagent until it is exhausted:

```plot
{"title": "Product yield limited by reagent supply", "xLabel": "moles of limiting reagent", "yLabel": "moles of product", "xRange": [0, 10], "yRange": [0, 10], "grid": true, "functions": [{"expr": "x", "label": "ideal yield", "color": "#2563eb"}]}
```

**Percent yield** = (actual / theoretical) $\times 100\%$ reports real-world loss.

**Next:** writing and balancing the reactions themselves.
