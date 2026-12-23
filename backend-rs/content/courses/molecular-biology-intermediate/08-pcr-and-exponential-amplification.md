
# PCR and exponential amplification

**Polymerase chain reaction (PCR)**, invented by **Kary Mullis**, amplifies a
chosen DNA region through repeated thermal cycles. Each cycle has three steps:
**denaturation** (~95 °C, melt strands), **annealing** (~50–65 °C, primers bind),
and **extension** (~72 °C, a thermostable **Taq polymerase** copies each
template).

```mermaid
flowchart LR
  DENAT["Denature (95C)"] --> ANNEAL["Anneal primers (~60C)"]
  ANNEAL --> EXTEND["Extend (72C, Taq)"]
  EXTEND --> DENAT
  EXTEND --> PROD["Doubled target copies"]
```

If every template is copied each cycle, copy number doubles: after $n$ cycles
$N = N_0 (1+E)^n$, with efficiency $E \approx 1$ for ideal doubling. The
amplification is **exponential** in cycle number:

```plot
{"title": "Exponential PCR amplification", "xLabel": "cycle number", "yLabel": "copies (relative)", "xRange": [0, 10], "yRange": [0, 10], "grid": true, "functions": [{"expr": "exp(0.3*x)", "label": "N = N0 (1+E)^n", "color": "#dc2626"}]}
```

In real reactions the curve eventually **plateaus** as reagents deplete. In
**quantitative PCR (qPCR)** a fluorescent signal is tracked each cycle; the
**cycle threshold ($C_t$)** — when signal crosses a threshold — is lower for
samples with more starting template, giving quantitation. **Reverse-transcription
PCR (RT-PCR)** first copies RNA to cDNA to measure gene expression.

**Next:** how mutations arise and get repaired.
