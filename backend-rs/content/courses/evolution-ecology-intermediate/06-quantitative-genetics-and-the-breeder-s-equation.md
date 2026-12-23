
# Quantitative genetics and the breeder's equation

Most ecologically important traits are **quantitative**, shaped by many loci plus
environment. We partition phenotypic variance: $V_P = V_G + V_E$, where genetic
variance splits further into additive, dominance and epistatic parts. The key
quantity is **narrow-sense heritability**, $h^2 = V_A / V_P$ — the fraction of
variance due to additively transmitted genes.

```mermaid
flowchart LR
  VP["V_P (phenotype)"] --> VG["V_G (genetic)"]
  VP --> VE["V_E (environment)"]
  VG --> VA["V_A additive"]
  VG --> VD["V_D dominance"]
  VG --> VI["V_I epistasis"]
```

The **breeder's equation** predicts one generation of response:
$$R = h^2 S$$
where $S$ is the **selection differential** (how far the breeding parents' mean
trait departs from the population mean) and $R$ is the **response** (the shift in
the offspring mean). High heritability converts selection into rapid change; low
heritability blunts it. For a fixed selection differential, response rises
linearly with heritability — the line breeders and field biologists live by.

```plot
{"title": "Response to selection versus heritability (fixed S)", "xLabel": "heritability h^2", "yLabel": "response R (units of S)", "xRange": [0, 1], "yRange": [0, 1], "grid": true, "functions": [{"expr": "x", "label": "R = h^2 * S", "color": "#2563eb"}]}
```

**Next:** the dynamics of populations and their interactions.
