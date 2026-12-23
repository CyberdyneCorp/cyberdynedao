
# Mass moment of inertia and the parallel-axis theorem

Rotational inertia depends on *where* mass sits, not just how much. The **mass moment of inertia** about an axis is $I=\int r^2\,dm$. Standard results: solid disk $I=\tfrac12 mR^2$, thin rod about its center $\tfrac{1}{12}mL^2$, solid sphere $\tfrac25 mR^2$.

The **parallel-axis theorem** shifts the axis from the centroid G to a parallel axis a distance $d$ away:
$$I = I_G + m d^2.$$
This is why a rod swung about its end ($\tfrac13 mL^2$) has four times the inertia of one swung about its center. The radius of gyration $k=\sqrt{I/m}$ packages the distribution as an equivalent distance.

```python
import numpy as np
m, L = 2.0, 1.5
I_G = m*L**2/12            # rod about center
I_end = I_G + m*(L/2)**2   # parallel-axis shift to the end
print(f"I_G={I_G:.3f}, I_end={I_end:.3f} kg*m^2, ratio={I_end/I_G:.1f}")
```

```plot
{"title": "Inertia about offset axis: I = I_G + m d^2", "xLabel": "offset d (m)", "yLabel": "I (kg m^2)", "xRange": [0,1], "yRange": [0,2.5], "grid": true, "functions": [{"expr": "0.375 + 2*x^2", "label": "I_G + m d^2", "color": "#16a34a"}]}
```

**Next:** writing the rigid-body equations of motion.
