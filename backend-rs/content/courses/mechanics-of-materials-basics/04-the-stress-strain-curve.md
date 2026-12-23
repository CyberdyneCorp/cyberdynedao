
# The stress-strain curve

Pull a standard specimen in a tension test and plot $\sigma$ against
$\varepsilon$ — the **stress-strain curve**, a fingerprint of the material. For a
ductile metal like mild steel it has clear regions: an initial **linear-elastic**
line, a **yield** point, a **strain-hardening** rise to the **ultimate tensile
strength** $\sigma_u$, then necking and **fracture**.

```plot
{"title": "Stress-strain curve (ductile metal)", "xLabel": "strain epsilon (-)", "yLabel": "stress sigma (MPa)", "xRange": [0, 0.06], "yRange": [0, 450], "grid": true, "functions": [{"expr": "200000*x", "label": "elastic: sigma = E*epsilon", "color": "#2563eb"}, {"expr": "250 + 3000*x", "label": "plastic / hardening", "color": "#dc2626"}]}
```

Key landmarks read off the curve:

- **Proportional / elastic limit** — end of recoverable, linear behaviour.
- **Yield strength $\sigma_y$** — onset of permanent (plastic) deformation; for
  metals without a sharp knee, the **0.2 % offset** method defines it.
- **Ultimate strength $\sigma_u$** — the peak stress.
- **Ductility** — total elongation or % reduction of area at fracture.

Brittle materials (cast iron, ceramics, concrete) have almost no plastic region
and fracture near the elastic limit. The **area under the curve** is the energy
absorbed per unit volume — small for brittle, large for tough materials. ASTM E8
standardises the metallic tension test.

**Next:** the elastic part written as a law — Hooke's law and stiffness $E$.
