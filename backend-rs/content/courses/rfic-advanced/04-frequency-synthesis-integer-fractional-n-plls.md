# Frequency synthesis: integer & fractional-N PLLs

Radios must hop to precise, switchable carrier frequencies locked to a crystal.
The **phase-locked loop (PLL)** does this: a **phase-frequency detector (PFD)**
compares a divided VCO output against the reference, a **charge pump + loop
filter** turns phase error into a control voltage, and the **VCO** retunes until
the loop locks. A feedback **divider $\div N$** sets the output:

$$f_{\text{out}} = N \cdot f_{\text{ref}}.$$

```mermaid
flowchart LR
  REF["reference f_ref (crystal)"] --> PFD["PFD"]
  PFD --> CP["charge pump + loop filter"]
  CP --> VCO["VCO → f_out"]
  VCO --> DIV["÷ N divider"]
  DIV --> PFD
```

- **Integer-N** — $N$ is an integer, so the **channel step equals $f_{\text{ref}}$**.
  Fine steps force a small $f_{\text{ref}}$, which forces a *narrow* loop bandwidth
  (slow) and a *large* $N$ (which multiplies in-band phase noise by $20\log N$).
- **Fractional-N** — a $\Sigma\Delta$ modulator **dithers** $N$ between integers so
  the *average* divide ratio is fractional. This decouples step size from
  $f_{\text{ref}}$: keep a high reference (fast loop, low $N$) yet get fine
  resolution — at the cost of **quantization (fractional) spurs** the modulator
  must noise-shape away.

The loop is a classic bandwidth trade-off: the plot shows total phase noise as the
loop bandwidth widens — wide tracks the VCO (good far out, lets reference noise
in close), narrow does the reverse; the optimum minimizes the integrated jitter.

```plot
{"title": "PLL phase noise vs loop bandwidth (find the crossover)", "xLabel": "offset frequency (relative)", "yLabel": "phase noise (dBc/Hz)", "xRange": [0.05, 5], "yRange": [-130, -80], "functions": [{"expr": "-118 + 6*x", "label": "reference + ÷N (in-band)", "color": "#2563eb"}, {"expr": "-92 - 20*log(x)/log(10)", "label": "free-running VCO", "color": "#dc2626"}], "points": [{"x": 1, "y": -92, "label": "loop bandwidth (crossover)", "color": "#16a34a", "size": 6}]}
```

**Next:** the inductors and transformers these loops and tanks rely on.
