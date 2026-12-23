
# Hydrostatic pressure and manometry

In a fluid **at rest** there is no shear, so the only stress is pressure, which
acts equally in all directions at a point (**Pascal's law**). Balancing forces
on a fluid element gives the **hydrostatic equation**:

$$\frac{dp}{dz} = -\rho g,$$

with $z$ measured upward. For a constant-density liquid this integrates to

$$p = p_0 + \rho g h,$$

so pressure grows linearly with depth $h$ below the surface — independent of the
container shape (the *hydrostatic paradox*).

```plot
{"title": "Gauge pressure vs depth in water", "xLabel": "depth h (m)", "yLabel": "gauge pressure p (kPa)", "xRange": [0, 10], "yRange": [0, 100], "grid": true, "functions": [{"expr": "9.81*x", "label": "p = rho g h", "color": "#2563eb"}]}
```

A **manometer** uses this linear law to measure pressure differences by reading
a column height. For a U-tube with a manometer fluid of density $\rho_m$,

$$p_A - p_B = (\rho_m - \rho)\,g\,\Delta h.$$

```mermaid
flowchart LR
  T["Tank pressure p_A"] --> U["U-tube manometer"]
  U --> R["Read height difference dh"]
  R --> C["p_A - p_B = (rho_m - rho) g dh"]
```

Pressures are quoted as **absolute** (from vacuum) or **gauge**
($p_{gauge}=p_{abs}-p_{atm}$). Standard atmosphere is $101.325\,\text{kPa}$.

**Next:** the resultant force a static fluid exerts on a submerged surface.
