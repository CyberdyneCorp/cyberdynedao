
# The tensile test & mechanical properties

Pull a standard specimen to failure and the **stress-strain curve** reveals a
material's whole mechanical character. Key landmarks:

- **Elastic region** — linear, slope $E$; unloads with no permanent set.
- **Yield strength** $\sigma_y$ — onset of permanent (plastic) deformation,
  measured at the **0.2 % offset**.
- **Ultimate tensile strength (UTS)** — the peak stress.
- **Ductility** — total plastic strain at fracture (% elongation).
- **Toughness** — the **area under the curve**, energy absorbed before fracture.

A ductile metal shows a long plastic plateau; a brittle ceramic snaps near the
elastic limit with almost no plastic strain. The schematic below rises elastically
($200x$), then yields and work-hardens more gently before necking:

```plot
{"title": "Ductile tensile curve: elastic then plastic to UTS", "xLabel": "strain ε (%)", "yLabel": "stress σ (MPa)", "xRange": [0, 20], "yRange": [0, 500], "grid": true, "functions": [{"expr": "250 + 90*sqrt(abs(x))", "label": "plastic / work hardening", "color": "#dc2626"}, {"expr": "200*x", "label": "elastic region (slope E)", "color": "#2563eb"}]}
```

Note the difference between **true stress** ($\sigma_t = F/A_\text{inst}$) and
engineering stress: as the cross-section necks, true stress keeps rising even
after the engineering curve turns over. Designers size parts against $\sigma_y$
with a **safety factor**, and choose tough materials where energy absorption
(crashworthiness) matters.

**Next:** test what you've learned.
