
# Bioisosterism

A **bioisostere** is a substituent or group that can replace another while
retaining similar biological activity, because the two share key physical or
electronic properties. Bioisosteric replacement is the scalpel of optimization:
it lets chemists fix a liability (metabolism, toxicity, solubility, patent space)
without losing potency.

Two families:

- **Classical** isosteres — atoms/groups with the same valence and similar size:
  $-\mathrm{CH}_2-$ / $-\mathrm{O}-$ / $-\mathrm{NH}-$ / $-\mathrm{S}-$; or
  $-\mathrm{F}$ for $-\mathrm{H}$.
- **Non-classical** isosteres — different structures with similar function: a
  **tetrazole** or acylsulfonamide for a **carboxylic acid** (same acidity and
  H-bonding, better permeability); a **bioisosteric amide** surrogate; or
  replacing a phenyl with a bicyclo[1.1.1]pentane to cut metabolism.

Fluorine deserves special mention: tiny, electron-withdrawing, it blocks
oxidative metabolism at that site, lowers pKa of nearby groups, and modulates
logP — so adding F often *extends* metabolic half-life. As more labile sites are
capped, the metabolic clearance falls and half-life rises:

```plot
{"title": "Half-life extension as labile sites are blocked", "xLabel": "metabolic blocking (e.g. F substitutions)", "yLabel": "relative half-life", "xRange": [0, 6], "yRange": [0, 6], "grid": true, "functions": [{"expr": "exp(0.3*x)", "label": "t1/2", "color": "#16a34a"}]}
```

```mermaid
flowchart TB
  PROB["Liability (metabolism / tox / solubility)"] --> CL["Classical isostere (CH2/O/NH/S; H->F)"]
  PROB --> NCL["Non-classical (COOH -> tetrazole)"]
  CL --> FIX["Same activity, fixed liability"]
  NCL --> FIX
```

**Next:** how drugs that inhibit enzymes do so, kinetically.
