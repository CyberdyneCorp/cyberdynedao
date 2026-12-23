# PBPK modelling: mechanistic whole-body simulation

Where QSAR predicts a single property, **physiologically based pharmacokinetic
(PBPK)** models simulate the *whole concentration-time course* mechanistically.
The body is a set of compartments — liver, gut, kidney, fat, brain — connected by
blood flow, each described by a mass-balance differential equation:

$$V_t\frac{dC_t}{dt}=Q_t\left(C_{art}-\frac{C_t}{K_{p,t}}\right)-CL_t\,C_t$$

with tissue volume $V_t$, blood flow $Q_t$, tissue:plasma partition $K_{p,t}$ and
tissue clearance $CL_t$. The inputs are physiology (from databases) plus
drug-specific ADMET parameters — often predicted in silico ($f_u$, $CL_{int}$,
$P_{app}$, logP).

```mermaid
flowchart TB
  G[Gut] --> Li[Liver]
  Li --> Bl[Blood pool]
  Bl --> Ki[Kidney]
  Bl --> Fa[Fat]
  Bl --> Br[Brain]
  Ki --> Ur[Urine]
```

The payoff: PBPK predicts plasma curves for new doses, routes, populations
(pediatric, hepatic-impaired) and **DDIs** without new clinical trials.

```plot
{"title": "PBPK oral profile: absorption then elimination", "xLabel": "Time (h)", "yLabel": "Concentration", "xRange": [0,12], "yRange": [0,5], "grid": true, "functions": [{"expr": "5*(exp(-0.3*x)-exp(-1.2*x))", "label": "oral one-compartment", "color": "#2563eb"}]}
```

Regulators (FDA, EMA) now accept PBPK in submissions, especially for DDI and
special-population dosing. Platforms include **Simcyp**, **GastroPlus** and the
open-source **PK-Sim/OSP**.

**Next:** assembling a full in-silico ADMET pipeline.
