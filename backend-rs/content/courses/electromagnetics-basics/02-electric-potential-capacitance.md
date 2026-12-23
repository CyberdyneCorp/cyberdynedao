# Electric potential & capacitance

The field tells you the force; **electric potential** tells you the energy. The
potential $V$ is the potential energy per unit charge, and it is what your
voltmeter actually measures.

## Potential of a point charge

$$V = \frac{1}{4\pi\varepsilon_0}\,\frac{Q}{r}, \qquad \vec{E} = -\nabla V.$$

The field is the **downhill slope** of potential. Surfaces of constant $V$ are
**equipotentials**, and field lines always cross them at right angles - like
contour lines and steepest-descent paths on a topographic map. The potential of
a point charge falls off as $1/r$ (gentler than the $1/r^2$ field):

```plot
{"title": "Potential and field of a point charge vs distance", "xLabel": "distance r (m)", "yLabel": "value (relative)", "xRange": [0.2, 4], "yRange": [0, 8], "grid": true, "functions": [{"expr": "1/x", "label": "potential V ~ 1/r", "color": "#2563eb"}, {"expr": "1/(x^2)", "label": "field E ~ 1/r^2", "color": "#dc2626"}]}
```

## Capacitance: storing charge

Two conductors separated by an insulator form a **capacitor**. Apply a voltage
and they store equal and opposite charge; the ratio is the **capacitance**:

$$C = \frac{Q}{V}, \qquad C_{\text{parallel plate}} = \frac{\varepsilon_0\,A}{d}.$$

More plate area or a thinner gap means more capacitance. Slide the gap $d$ and
watch capacitance climb as the plates get closer:

```plot
{"title": "Parallel-plate capacitance vs gap (slide area A)", "xLabel": "plate gap d (mm)", "yLabel": "capacitance (pF)", "xRange": [0.1, 5], "yRange": [0, 200], "grid": true, "controls": [{"name": "A", "range": [50, 400], "value": 100, "label": "plate area A (cm^2)"}], "functions": [{"expr": "8.854*A/x", "label": "C = eps0 A / d"}]}
```

## Energy stored

$$U = \tfrac{1}{2} C V^2 = \tfrac{1}{2} Q V = \frac{Q^2}{2C}.$$

This energy lives in the **electric field** between the plates, at a density
$u = \tfrac{1}{2}\varepsilon_0 E^2$.

## Where this shows up

Capacitors are everywhere: **smoothing** power supplies, **timing** circuits,
**touchscreens** (your finger changes a capacitance), **DRAM** cells (one bit =
one tiny charged capacitor), and the **defibrillator** that dumps a stored joule
burst into a heart.

```matlab
eps0 = 8.854e-12; A = 0.01; d = 1e-3;
C = eps0*A/d;             % parallel-plate capacitance (F)
U = 0.5*C*12^2;           % energy stored at 12 V (J)
```

```python
eps0, A, d = 8.854e-12, 0.01, 1e-3
C = eps0*A/d              # capacitance (F)
U = 0.5*C*12**2           # energy at 12 V (J)
```

**Next:** moving charge makes magnetism.
