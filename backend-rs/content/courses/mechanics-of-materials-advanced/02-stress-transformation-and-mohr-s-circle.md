
# Stress transformation and Mohr's circle

At a point under **plane stress** ($\sigma_x,\sigma_y,\tau_{xy}$), the stresses
on a plane rotated by $\theta$ follow the **transformation equations**:

$$\sigma_{x'} = \frac{\sigma_x+\sigma_y}{2} + \frac{\sigma_x-\sigma_y}{2}\cos 2\theta + \tau_{xy}\sin 2\theta.$$

The rotation angle that removes shear gives the **principal stresses**:

$$\sigma_{1,2} = \frac{\sigma_x+\sigma_y}{2} \pm \sqrt{\left(\frac{\sigma_x-\sigma_y}{2}\right)^2 + \tau_{xy}^2},$$

and the radius of that root is the **maximum in-plane shear stress**. Plotting
$(\sigma,\tau)$ as $\theta$ varies traces **Mohr's circle**, centred at the
average normal stress with that radius:

```plot
{"title": "Mohr's circle: shear vs normal stress as plane rotates", "xLabel": "normal stress sigma (MPa)", "yLabel": "shear stress tau (MPa)", "xRange": [-20, 120], "yRange": [-60, 60], "grid": true, "functions": [{"expr": "sqrt(abs(2500 - (x-50)^2))", "label": "upper half of Mohr circle", "color": "#2563eb"}, {"expr": "-sqrt(abs(2500 - (x-50)^2))", "label": "lower half", "color": "#16a34a"}]}
```

```python
import numpy as np

sx, sy, txy = 80.0, 20.0, 30.0          # MPa
avg = (sx+sy)/2
R = np.hypot((sx-sy)/2, txy)
s1, s2 = avg+R, avg-R
theta_p = 0.5*np.degrees(np.arctan2(2*txy, sx-sy))
print(f"sigma1 = {s1:.1f}, sigma2 = {s2:.1f} MPa, tau_max = {R:.1f} MPa, theta_p = {theta_p:.1f} deg")
```

Principal stresses feed directly into the failure theories.

**Next:** members under several loads at once — combined loading.
