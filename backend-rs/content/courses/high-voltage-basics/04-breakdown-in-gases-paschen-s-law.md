# Breakdown in gases & Paschen's law

When the field in a gas gets high enough, a free electron accelerates, collides
with a molecule and knocks out **more** electrons — an **electron avalanche**.
When the avalanche becomes self-sustaining (the **Townsend criterion**), the gap
flashes over.

The remarkable result, **Paschen's law**, is that the breakdown voltage of a gap
depends not on the spacing $d$ alone but on the **product** $pd$ (pressure ×
distance):

$$V_b = \frac{B\,(pd)}{\ln\!\big(A\,(pd)\big) - \ln\ln(1+1/\gamma)}.$$

Plotting $V_b$ against $pd$ gives the famous **Paschen curve** with a **minimum**.
To the right (large $pd$) there are many collisions, so a high field is needed.
To the left (small $pd$) electrons rarely hit anything and can't start an
avalanche, so the voltage rises again. The dip in between is the easiest place to
break down:

```plot
{"title": "Paschen curve: breakdown voltage vs p·d (note the minimum)", "xLabel": "p·d (relative units)", "yLabel": "breakdown voltage V_b (relative)", "xRange": [0.2, 8], "yRange": [0, 6], "functions": [{"expr": "5*x/(1.5 + 2.5*x)*(1 + 1/x)", "label": "Paschen V_b(pd)", "color": "#2563eb"}], "points": [{"x": 1, "y": 2.5, "label": "Paschen minimum", "color": "#dc2626", "size": 7}]}
```

Practical consequences: at the minimum even a few hundred volts can flash a tiny
gap (a hazard in vacuum gaps and aircraft at altitude), and pressurising a gas
(moving right) raises its withstand — exactly what gas-insulated switchgear
exploits.

**Next:** liquids and solids, where breakdown is messier and permanent.
