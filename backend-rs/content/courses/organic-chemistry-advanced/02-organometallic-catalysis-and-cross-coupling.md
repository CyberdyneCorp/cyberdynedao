
# Organometallic catalysis and cross-coupling

Transition-metal catalysis transformed how C–C and C–heteroatom bonds are made.
The **palladium cross-couplings** — Suzuki–Miyaura (boronic acids), Negishi
(organozincs), Stille (stannanes), Heck (alkenes), Sonogashira (alkynes) and
Buchwald–Hartwig (C–N) — earned the 2010 Nobel Prize and dominate
pharmaceutical synthesis.

Their shared catalytic cycle is:

1. **Oxidative addition** of an aryl/vinyl halide to Pd(0) → Pd(II).
2. **Transmetalation** transferring the organic group from the partner (e.g.
   boronate) to Pd.
3. **Reductive elimination** forming the new C–C bond and regenerating Pd(0).

Other pillars: **olefin metathesis** (Grubbs/Schrock catalysts) reshuffles C=C
bonds for ring closure and cross metathesis; **asymmetric hydrogenation** (Knowles,
Noyori) sets stereocenters catalytically.

A catalyst lowers $E_a$ without being consumed, so it raises rate enormously and
lets one metal centre turn over many times (high TON). The Arrhenius gap between
catalysed and uncatalysed paths is the whole game:

```plot
{"title": "Catalysis lowers Ea — rate enhancement", "xLabel": "Ea reduction (relative)", "yLabel": "rate enhancement factor", "xRange": [0, 8], "yRange": [0, 60], "grid": true, "functions": [{"expr": "exp(0.5*x)", "label": "exp(ΔEa/RT)", "color": "#16a34a"}]}
```

```mermaid
flowchart LR
  Pd0["Pd(0)"] -->|"oxidative addition Ar-X"| PdII["Ar-Pd(II)-X"]
  PdII -->|"transmetalation R-[B]"| PdR["Ar-Pd(II)-R"]
  PdR -->|"reductive elimination"| Prod["Ar-R + Pd(0)"]
  Prod --> Pd0
```

**Next:** reactions with no intermediates at all — pericyclic chemistry.
