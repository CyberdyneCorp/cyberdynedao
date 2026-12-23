
# Quantitative genetics and heritability

Many traits — height, blood pressure, yield — are **quantitative**: continuous,
shaped by many genes plus environment. Their study partitions the **phenotypic
variance**:

$$V_P = V_G + V_E,$$

genetic plus environmental variance (ignoring interaction). The genetic part
splits further into **additive** ($V_A$), **dominance** ($V_D$) and **epistatic**
components.

```mermaid
flowchart LR
  VP["Phenotypic variance V_P"] --> VG["Genetic V_G"]
  VP --> VE["Environmental V_E"]
  VG --> VA["Additive V_A"]
  VG --> VD["Dominance V_D"]
```

Two heritabilities matter. **Broad-sense** $H^2 = V_G/V_P$; **narrow-sense**
$h^2 = V_A/V_P$, the fraction of variance that responds predictably to selection.
Narrow-sense heritability drives the **breeder's equation**:

$$R = h^2 S,$$

the response to selection $R$ equals $h^2$ times the selection differential $S$.

```plot
{"title": "Response to selection vs heritability (fixed S)", "xLabel": "narrow-sense heritability h^2 (x10)", "yLabel": "response R (relative)", "xRange": [0, 10], "yRange": [0, 10], "grid": true, "functions": [{"expr": "x", "label": "R = h^2 S", "color": "#2563eb"}]}
```

Heritability is **population- and environment-specific**, not a fixed property of
a trait, and says nothing about differences *between* groups. It is estimated
from resemblance among relatives (twin studies, parent-offspring regression) or,
modernly, from genome-wide marker data (GREML).

**Next:** test the quantitative core.
