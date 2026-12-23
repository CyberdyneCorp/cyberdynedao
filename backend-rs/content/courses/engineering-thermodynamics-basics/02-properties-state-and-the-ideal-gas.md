
# Properties, state and the ideal gas

A **property** is a measurable characteristic of a system at equilibrium:
pressure $p$, temperature $T$, specific volume $v$, internal energy $u$, enthalpy
$h$, entropy $s$. Properties are either **intensive** (independent of size: $p$,
$T$, $v$) or **extensive** (scale with mass: $V$, $U$, $S$).

The **state** is the full set of property values. The **state postulate** says a
simple compressible substance's state is fixed by **two independent intensive
properties**. Fix two, and all the rest follow.

For gases at low density the **ideal gas law** links them:

$$pv = RT \qquad pV = mRT$$

with $R = R_u/M$ the specific gas constant ($R_u = 8.314$ J/mol·K). For air,
$R = 287$ J/kg·K. Isotherms ($pv = \text{const}$) are hyperbolas on a p-v diagram:

```plot
{"title": "Ideal-gas isotherms p = RT/v (air)", "xLabel": "specific volume v (m^3/kg)", "yLabel": "pressure p (kPa)", "xRange": [0.2, 1.5], "yRange": [0, 500], "grid": true, "functions": [{"expr": "287*300/x/1000", "label": "T=300 K", "color": "#2563eb"}, {"expr": "287*450/x/1000", "label": "T=450 K", "color": "#dc2626"}]}
```

Real substances near phase change need property **tables** or equations of state
(e.g. CoolProp), but the ideal gas captures air, combustion gases and many cycles
to within a few percent.

**Next:** how we agree on "hotter" - temperature and the zeroth law.
