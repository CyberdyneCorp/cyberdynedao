
# Helical compression spring design

A helical compression spring trades load for deflection. Its **rate** (stiffness)
depends on wire diameter $d$, mean coil diameter $D$, active coils $N_a$ and the
shear modulus $G$:

$$k = \frac{G\,d^4}{8\,D^3\,N_a}.$$

The wire carries **torsional shear stress**, amplified at the inner coil by the
**Wahl factor** $K_W$ that corrects for curvature and direct shear:

$$\tau = K_W\,\frac{8\,F\,D}{\pi\,d^3}, \qquad
K_W = \frac{4C-1}{4C-4} + \frac{0.615}{C}, \quad C=\frac{D}{d}.$$

```python
import numpy as np

G = 79.3e9        # Pa music wire
d = 0.0030        # m wire diameter
D = 0.024         # m mean coil diameter
Na = 8.0
k = G*d**4/(8*D**3*Na)
C = D/d
Kw = (4*C-1)/(4*C-4) + 0.615/C
F = 120.0         # N
tau = Kw*8*F*D/(np.pi*d**3)/1e6
print(f"rate k = {k:.0f} N/m, C = {C:.1f}, Kw = {Kw:.2f}, tau = {tau:.0f} MPa")
```

```plot
{"title": "Spring force vs deflection (linear rate)", "xLabel": "deflection x (mm)", "yLabel": "force F (N)", "xRange": [0, 30], "yRange": [0, 300], "grid": true, "functions": [{"expr": "9.7*x", "label": "F = k x", "color": "#2563eb"}]}
```

Dynamic springs must also avoid **surge** — resonance of the coil as a wave
medium — so the natural frequency is kept well above the forcing frequency.
Buckling and solid-height stress complete the design checks.

**Next:** fatigue of welded joints.
