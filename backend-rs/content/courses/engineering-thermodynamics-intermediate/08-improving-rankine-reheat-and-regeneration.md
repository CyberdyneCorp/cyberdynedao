
# Improving Rankine: reheat and regeneration

The ideal Rankine cycle is a starting point; real plants squeeze more out of the
fuel with two refinements that raise the *mean temperature of heat addition*.

**Reheat.** Expanding all the way in one turbine stage drives the steam wet
(droplets erode blades). Instead, expand partway, return the steam to the boiler
for a **reheat** to high temperature, then expand again. This keeps turbine exit
quality high and adds work.

```mermaid
flowchart LR
  B[Boiler] --> HP[HP turbine]
  HP --> RH[Reheater]
  RH --> LP[LP turbine]
  LP --> C[Condenser]
  C --> P[Pump] --> B
```

**Regeneration.** Bleed (extract) some steam partway through the turbine and use
it to **preheat the feedwater** in a feedwater heater. Less cold liquid enters the
boiler, so the average heat-addition temperature rises and external heat input
drops - directly improving $\eta$.

$$\eta_{regen} = 1 - \frac{q_{out}}{q_{in}}, \quad q_{in}\downarrow \Rightarrow \eta\uparrow$$

Combined, modern supercritical reheat-regenerative plants reach ~45-48% thermal
efficiency. Adding feedwater heaters shows diminishing returns:

```plot
{"title": "Efficiency gain vs number of feedwater heaters", "xLabel": "number of feedwater heaters", "yLabel": "efficiency gain (points)", "xRange": [0, 8], "yRange": [0, 6], "grid": true, "functions": [{"expr": "6*(1-exp(-0.4*x))", "label": "diminishing returns", "color": "#dc2626"}]}
```

```python
# Optimal open-FWH extraction pressure ~ geometric mean of boiler & condenser p
p_boiler, p_cond = 15000.0, 10.0  # kPa
p_extract = (p_boiler * p_cond) ** 0.5
print(f"Suggested extraction pressure ~ {p_extract:.0f} kPa")
```

**Next:** consolidate the intermediate cycle toolkit.
