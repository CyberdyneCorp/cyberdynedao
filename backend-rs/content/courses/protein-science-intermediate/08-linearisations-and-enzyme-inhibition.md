
# Linearisations and enzyme inhibition

Before nonlinear fitting was routine, kineticists linearised the
Michaelis-Menten equation. The **Lineweaver-Burk** (double-reciprocal) plot
graphs $1/v$ against $1/[\mathrm{S}]$ as a line with slope $K_m/V_{max}$ and
intercept $1/V_{max}$; it is intuitive but weights low-substrate points heavily.
The **Eadie-Hofstee** ($v$ vs $v/[\mathrm{S}]$) and **Hanes-Woolf**
($[\mathrm{S}]/v$ vs $[\mathrm{S}]$) plots distribute error better. Today we fit
the hyperbola directly by nonlinear regression.

**Inhibitors** alter kinetics diagnostically. A **competitive** inhibitor binds
the active site and raises apparent $K_m$ while leaving $V_{max}$ unchanged. A
**noncompetitive** inhibitor binds elsewhere and lowers $V_{max}$ without
changing $K_m$. **Uncompetitive** inhibitors bind only ES, lowering both.

```mermaid
flowchart LR
  I["Inhibitor"] --> C["Competitive: Km up, Vmax same"]
  I --> NC["Noncompetitive: Vmax down, Km same"]
  I --> UC["Uncompetitive: Km and Vmax down"]
```

In a Lineweaver-Burk plot, competitive inhibition pivots the line about the
shared $1/V_{max}$ intercept while increasing the slope:

```plot
{"title": "Lineweaver-Burk: control vs competitive inhibitor", "xLabel": "1/[S]", "yLabel": "1/v", "xRange": [0, 5], "yRange": [0, 6], "grid": true, "functions": [{"expr": "0.5*x+1", "label": "control", "color": "#2563eb"}, {"expr": "1.2*x+1", "label": "+ competitive inhibitor", "color": "#dc2626"}]}
```

**Next:** check your understanding of folding and kinetics.
