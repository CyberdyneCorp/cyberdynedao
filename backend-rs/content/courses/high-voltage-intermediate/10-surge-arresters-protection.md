# Surge arresters & protection

A **surge arrester** is a voltage-dependent shunt that does **nothing** at normal
voltage and conducts **hard** when an overvoltage arrives, clamping it to a safe
level and diverting the surge energy to earth.

Modern arresters use **metal-oxide varistors (MOV)** — sintered zinc-oxide blocks
with an extremely **non-linear** $V$–$I$ characteristic:

$$I \propto V^{\alpha}, \qquad \alpha \approx 20\text{–}50.$$

Below the knee they leak microamps; just above it the current rises by orders of
magnitude for a tiny voltage increase, so the voltage is **clamped** almost flat
even as the surge current soars. That sharp knee is the whole trick:

```plot
{"title": "Metal-oxide arrester V–I: voltage clamps above the knee", "xLabel": "voltage across arrester (relative)", "yLabel": "current through arrester (relative)", "xRange": [0, 1.4], "yRange": [0, 6], "functions": [{"expr": "(x/1.0)^25", "label": "I ∝ V^α (α ≈ 25)", "color": "#2563eb"}], "points": [{"x": 1.0, "y": 1.0, "label": "knee / protective level", "color": "#dc2626", "size": 7}]}
```

Older designs added a **series spark gap** with silicon-carbide blocks; MOV
arresters dropped the gap because the ZnO non-linearity alone is sharp enough.
Selecting an arrester means picking its **MCOV** (max continuous operating
voltage) above the system's sustained voltage yet low enough that its protective
level keeps the coordination margin to the equipment BIL. Position matters too:
arresters work best mounted **close** to the apparatus they protect, since the
surge re-doubles travelling down the connecting lead.

**Next:** test what you've learned.
