
# Bulk and sheet forming

Forming plastically deforms solid metal above its yield stress without melting.
**Bulk forming** (forging, rolling, extrusion, drawing) imposes large
three-dimensional strains; **sheet forming** (bending, deep drawing, stamping)
works thin stock where the thickness stays roughly constant.

The flow stress of most metals rises with plastic strain — **strain hardening** —
following a power law:

$$\sigma = K\,\varepsilon^{n}$$

where $K$ is the strength coefficient and $n$ the strain-hardening exponent.
A larger $n$ spreads deformation and improves formability (it delays necking; in
tension, necking begins near $\varepsilon = n$).

```plot
{"title": "Flow stress: strength coefficient and strain hardening", "xLabel": "true strain ε", "yLabel": "flow stress σ (MPa)", "xRange": [0, 0.6], "yRange": [0, 700], "grid": true, "functions": [{"expr": "600*x^0.25", "label": "σ = K ε^n, n=0.25", "color": "#2563eb"}, {"expr": "600*x^0.5", "label": "n=0.5 (more formable)", "color": "#16a34a"}]}
```

Hot working (above recrystallization) lowers forces and erases hardening but
gives a rougher, oxidized surface; cold working raises strength and surface
finish but needs higher forces and may require annealing between steps. Sheet
limits are mapped on a **forming limit diagram (FLD)**, beyond which the sheet
necks or tears.

**Next:** cutting material away by machining.
