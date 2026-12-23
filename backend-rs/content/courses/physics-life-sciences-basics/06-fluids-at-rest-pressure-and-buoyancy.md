
# Fluids at rest: pressure and buoyancy

Pressure is force per unit area, $P = F/A$, measured in pascals (1 mmHg ≈ 133
Pa). In a fluid at rest, pressure rises with depth: $P = P_0 + \rho g h$. This
**hydrostatic** term explains why blood pressure in your feet exceeds that in
your head when standing — a column of blood ~1.3 m tall adds roughly 100 mmHg.

**Archimedes' principle** states the buoyant force equals the weight of displaced
fluid, $F_B = \rho_{fluid}\,V\,g$. A fish tunes its density toward that of water
with a gas-filled swim bladder to hover effortlessly; humans float more easily in
dense seawater than in fresh water.

Surface tension, another rest property, lets water striders stand on ponds and
shapes the alveolar films in your lungs.

```plot
{"title": "Hydrostatic pressure vs depth in water", "xLabel": "depth (m)", "yLabel": "gauge pressure (kPa)", "xRange": [0, 10], "yRange": [0, 100], "grid": true, "functions": [{"expr": "9.81*x", "label": "rho*g*h", "color": "#2563eb"}]}
```

Each 10 m of water adds about one atmosphere — a fact every diver lives by.

**Next:** fluids in motion and blood flow.
