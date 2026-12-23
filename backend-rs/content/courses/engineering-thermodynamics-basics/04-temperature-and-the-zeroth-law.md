
# Temperature and the zeroth law

Temperature is the property that decides the *direction* of heat flow: energy
moves spontaneously from hot to cold. But what makes a thermometer trustworthy?
The **zeroth law of thermodynamics**:

> If two bodies are each in thermal equilibrium with a third, they are in thermal
> equilibrium with each other.

```mermaid
flowchart LR
  A[Body A] --- C[Thermometer C]
  B[Body B] --- C
  A -. "same reading => equal T" .- B
```

This is exactly what licenses a thermometer: the third body C carries a
reproducible property (column height, resistance, EMF) we call temperature. It
sounds obvious, but it is an independent axiom - hence "zeroth".

**Scales.** The **Kelvin** scale is absolute and thermodynamic: $T(\text{K}) =
T(^{\circ}\text{C}) + 273.15$. All thermodynamic relations (ideal gas, Carnot
efficiency, entropy) demand absolute temperature. The ideal-gas thermometer
extrapolates pressure to zero to define $0$ K.

```plot
{"title": "Constant-volume gas thermometer: p vs T (linear)", "xLabel": "temperature T (K)", "yLabel": "pressure p (kPa)", "xRange": [0, 600], "yRange": [0, 200], "grid": true, "functions": [{"expr": "0.3*x", "label": "p ∝ T at fixed v", "color": "#16a34a"}]}
```

The straight line through the origin in Kelvin is why $-273.15\,^{\circ}$C is
absolute zero: extrapolated, the gas pressure would vanish.

**Next:** the first currency of energy transfer - work.
