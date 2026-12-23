
# Factor of safety and the design equation

Designs never run at the failure stress. The **factor of safety** (FoS, $n$)
compares a strength measure against the actual stress:

$$n = \frac{S}{\sigma}, \qquad \sigma_{\text{allow}} = \frac{S}{n},$$

where $S$ is usually the yield strength $S_y$ for ductile parts (or ultimate
$S_{ut}$ for brittle ones). The **design equation** states that the equivalent
stress must stay below the allowable: $\sigma \le S/n$. Rearranged, it sizes the
part directly.

How big should $n$ be? It encodes everything you *don't* know: load
uncertainty, material scatter, analysis accuracy, consequences of failure.
Typical values run ~1.25-1.5 for well-known aerospace loads up to 3-5 for civil
or shock-loaded machinery. Larger $n$ means a bigger, heavier, costlier part —
safety trades against weight:

```plot
{"title": "Allowable stress vs factor of safety (Sy = 350 MPa)", "xLabel": "factor of safety n", "yLabel": "allowable stress (MPa)", "xRange": [1, 6], "yRange": [0, 360], "grid": true, "functions": [{"expr": "350/x", "label": "sigma_allow = Sy / n", "color": "#2563eb"}]}
```

Modern practice splits the lumped FoS into **partial factors** on loads and on
resistance (ASME, Eurocode LRFD), better matching each source of uncertainty.

```mermaid
flowchart LR
  S["Strength S (Sy or Sut)"] --> DIV["Divide by FoS n"]
  DIV --> AL["Allowable stress"]
  AL --> SZ["Size part: sigma <= S / n"]
```

**Next:** why a notch can halve the strength — stress concentration.
