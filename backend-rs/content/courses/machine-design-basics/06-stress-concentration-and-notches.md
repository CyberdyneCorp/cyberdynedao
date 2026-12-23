
# Stress concentration and notches

Real parts have holes, fillets, keyways and shoulders. At these geometric
discontinuities the stress spikes far above the nominal value. The **stress
concentration factor** captures it:

$$\sigma_{\max} = K_t\,\sigma_{\text{nom}},$$

where $K_t$ depends only on geometry (the ratio of fillet radius to width, hole
size to plate width, etc.) and is read from standard **Peterson charts**. A small
hole in a wide plate gives $K_t \approx 3$ — a tripling of stress at the hole
edge. Sharp re-entrant corners are worse; generous fillet radii are the cheapest
fix:

```plot
{"title": "Kt for a filleted shoulder vs radius ratio r/d", "xLabel": "fillet radius ratio r/d", "yLabel": "stress concentration factor Kt", "xRange": [0.02, 0.3], "yRange": [1, 3], "grid": true, "functions": [{"expr": "1 + 0.6/sqrt(x)*0.2", "label": "Kt decreases as r grows", "color": "#dc2626"}]}
```

For **ductile** materials under **static** load, local yielding redistributes the
peak, so $K_t$ is often ignored statically. But under **fatigue** (and always for
brittle materials), the notch governs life through the fatigue notch factor $K_f$.

```mermaid
flowchart LR
  G["Geometry: hole, fillet, keyway"] --> KT["Kt from Peterson chart"]
  KT --> PK["sigma_max = Kt * sigma_nom"]
  PK --> ST["Static + ductile -> often ignore"]
  PK --> FT["Fatigue / brittle -> critical (Kf)"]
```

**Next:** the loads that come and go — fluctuating loads and fatigue intuition.
