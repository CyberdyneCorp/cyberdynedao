
# Boundary layers and flow separation

Prandtl's 1904 insight: viscosity matters mostly in a **thin boundary layer**
near a surface, where velocity rises from zero (no-slip) to the free-stream
value. For a laminar flat plate the **Blasius solution** gives the layer
thickness and wall friction:

$$\frac{\delta}{x} \approx \frac{5.0}{\sqrt{\mathrm{Re}_x}},\qquad C_f = \frac{0.664}{\sqrt{\mathrm{Re}_x}}.$$

The layer thickens downstream and **transitions** to turbulent near
$\mathrm{Re}_x\approx 5\times10^5$, becoming thicker but more resistant to
**separation**.

**Separation** occurs when an **adverse pressure gradient** ($dp/dx>0$) decelerates
near-wall fluid until it reverses, detaching the layer. This is the cause of
**stall** on wings and the large pressure (form) drag on bluff bodies. Turbulent
layers carry more momentum near the wall and separate later — which is why a golf
ball's dimples reduce drag.

```plot
{"title": "Laminar boundary-layer growth (Blasius)", "xLabel": "distance x (m)", "yLabel": "delta (mm)", "xRange": [0, 1], "yRange": [0, 12], "grid": true, "functions": [{"expr": "5000*sqrt(1.5e-5*x/20)", "label": "delta = 5x / sqrt(Re_x)", "color": "#2563eb"}]}
```

```mermaid
flowchart LR
  FP["Favorable dp/dx < 0"] --> AT["Layer stays attached"]
  AP["Adverse dp/dx > 0"] --> SE["Near-wall reversal -> separation"]
  SE --> WK["Wake + form drag"]
```

```python
import numpy as np

U, nu, x = 20.0, 1.5e-5, 0.5
Re_x = U*x/nu
delta = 5.0*x/np.sqrt(Re_x)
Cf = 0.664/np.sqrt(Re_x)
print(f"Re_x={Re_x:.2e}, delta={delta*1000:.2f} mm, Cf={Cf:.4e}")
```

**Next:** drag, lift and the forces on bluff and streamlined bodies.
