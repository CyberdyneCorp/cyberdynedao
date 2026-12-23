
# Convection and Newton's law of cooling

When a fluid flows past a surface at a different temperature, heat crosses the
**thermal boundary layer**. The engineering rate law is **Newton's law of
cooling**:

$$q = h\,A\,(T_s - T_\infty),$$

where $T_s$ is the surface temperature, $T_\infty$ the free-stream fluid
temperature, $A$ the area, and $h$ the **convection heat-transfer coefficient**
(W/m²·K). Unlike $k$, $h$ is *not* a material property — it lumps together fluid
properties, flow speed and geometry, and is the hardest quantity to pin down.

- **Natural (free) convection** — buoyancy-driven; $h \approx 2$–25 W/m²·K for
  air, larger for water.
- **Forced convection** — fan or pump driven; $h \approx 25$–250 for gases,
  hundreds to thousands for liquids.
- **Phase change** (boiling, condensation) — $h$ in the thousands to tens of
  thousands.

Cooling of a hot object follows the law: heat rate is linear in $\Delta T$, and
larger $h$ steepens the line:

```plot
{"title": "Newton's law of cooling: heat rate vs temperature difference", "xLabel": "T_s - T_inf (K)", "yLabel": "heat rate q (W)", "xRange": [0, 50], "yRange": [0, 600], "grid": true, "functions": [{"expr": "0.2*25*x", "label": "h=25 (forced air)", "color": "#2563eb"}, {"expr": "0.2*5*x", "label": "h=5 (natural air)", "color": "#16a34a"}]}
```

A lumped object cooling in time obeys $T(t)-T_\infty = (T_0-T_\infty)e^{-t/\tau}$
with $\tau = \rho V c_p/(hA)$ — exponential approach to ambient. We treat this
transient case quantitatively in the Intermediate course.

**Next:** radiation — heat exchanged as electromagnetic waves.
