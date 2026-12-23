# RFIC layout, packaging & EM coupling

At RF the **layout is the schematic**. A few microns of metal is an inductor; two
nearby traces are a coupling capacitor; the package and bond wires are part of
the matching network. Sloppy layout turns a working circuit into an oscillator,
a desensitised receiver, or a failed match.

The dominant hazards:

- **Parasitics** — every interconnect adds $L$, $C$ and $R$ that detune tanks and
  matching; extract and re-simulate (post-layout) before trusting anything.
- **EM coupling** — inductors radiate and pick up; the LO can couple into the LNA,
  or the PA into the VCO ("pulling"). Fixes: spacing, orientation, guard rings,
  **patterned ground shields**, and symmetry.
- **Substrate coupling** — digital switching noise travels through the common
  silicon into sensitive analog/RF nodes. Use **deep n-well isolation**, separate
  supplies and guard rings.
- **Grounding & supply** — a shared inductive ground/bond wire creates feedback
  and instability; use many bond wires, on-chip decoupling, and a clean RF ground.
- **Packaging** — bond-wire inductance ($\sim 1\,\text{nH/mm}$) and package
  parasitics shift the match; flip-chip / wafer-level packaging reduces it.

```mermaid
flowchart LR
  PA["PA (loud aggressor)"] -. EM / substrate coupling .-> VCO["VCO (victim → pulling)"]
  DIG["digital switching"] -. substrate noise .-> LNA["LNA (victim → desense)"]
  GUARD["guard rings + deep n-well + ground shields"] --> ISO["isolation"]
```

The plot shows how unwanted coupling falls with separation — every extra few
microns or guard structure buys isolation, the currency of a clean RF layout.

```plot
{"title": "Isolation improves with separation / shielding", "xLabel": "separation (relative)", "yLabel": "coupling isolation (dB)", "xRange": [1, 20], "yRange": [10, 70], "functions": [{"expr": "20 + 30*log(x)/log(10)", "label": "isolation (more = better)", "color": "#2563eb"}], "points": [{"x": 1, "y": 20, "label": "tight (risky)", "color": "#dc2626", "size": 6}, {"x": 10, "y": 50, "label": "well-spaced + shielded", "color": "#16a34a", "size": 6}]}
```

**Next:** put it all together — a full RX front-end budget.
