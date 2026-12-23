# Four-quadrant operation

Plot **torque** against **speed** with both signs allowed and you get four
quadrants. A drive's capability is defined by which quadrants it can operate in.

- **Quadrant I** — speed +, torque + → **forward motoring** (power into the
  load).
- **Quadrant II** — speed +, torque − → **forward braking / regeneration**
  (load drives the motor; power flows back).
- **Quadrant III** — speed −, torque − → **reverse motoring**.
- **Quadrant IV** — speed −, torque + → **reverse braking**.

```plot
{"title": "Four quadrants: motoring (power out) vs braking (power back)", "xLabel": "speed ω", "yLabel": "torque τ", "xRange": [-1.2, 1.2], "yRange": [-1.2, 1.2], "functions": [{"expr": "0*x", "label": "τ = 0", "color": "#94a3b8"}], "points": [{"x": 0.7, "y": 0.7, "label": "I: fwd motoring", "color": "#2563eb", "size": 6}, {"x": 0.7, "y": -0.7, "label": "II: fwd braking", "color": "#16a34a", "size": 6}, {"x": -0.7, "y": -0.7, "label": "III: rev motoring", "color": "#2563eb", "size": 6}, {"x": -0.7, "y": 0.7, "label": "IV: rev braking", "color": "#16a34a", "size": 6}]}
```

**Power** is $P = \tau\,\omega$: in quadrants I and III torque and speed have the
*same* sign, so power is positive (motoring). In II and IV they have *opposite*
signs, so power is negative — the machine is a **generator** and energy flows
back toward the converter.

A four-quadrant drive can accelerate, brake, reverse and hold a load in either
direction — essential for hoists, EVs and servos. A simple diode-rectifier drive
can only motor (the energy has nowhere to go on braking) unless a brake resistor
or active front-end is added.

**Next:** the basic ideas of controlling speed and torque.
