
# The second law and the Carnot limit

The first law forbids creating energy; it does **not** forbid a cup of coffee
spontaneously reheating itself. The **second law** supplies direction. Two
classic statements:

- **Kelvin-Planck:** no cycle can convert heat *entirely* into work from a single
  reservoir. Some heat must be rejected.
- **Clausius:** heat cannot flow from cold to hot with no other effect (a fridge
  needs work input).

```mermaid
flowchart TB
  H[Hot reservoir TH] -->|QH| E[Heat engine]
  E -->|W| L[Load]
  E -->|QL rejected| C[Cold reservoir TL]
```

The best *any* engine between two reservoirs can do is the reversible **Carnot
efficiency**, a function of absolute temperatures only:

$$\eta_{Carnot} = 1 - \frac{T_L}{T_H}$$

Real, irreversible engines fall below this ceiling. The curve shows why high
$T_H$ (or low $T_L$) is worth chasing:

```plot
{"title": "Carnot efficiency vs TH (TL = 300 K)", "xLabel": "hot source temperature TH (K)", "yLabel": "max efficiency", "xRange": [300, 1500], "yRange": [0, 1], "grid": true, "functions": [{"expr": "1-300/x", "label": "1 - TL/TH", "color": "#16a34a"}]}
```

For refrigerators and heat pumps the limit is a **coefficient of performance**:
$COP_{ref} = T_L/(T_H - T_L)$, $COP_{hp} = T_H/(T_H - T_L)$.

**Next:** the property that turns the second law into an equation - entropy.
