# Reflection & refraction at boundaries

When a wave meets a boundary between two media, part **reflects** and part
**transmits** (refracts). The boundary conditions on $\vec{E}$ and $\vec{B}$ set
exactly how much of each.

## Snell's law: the bending

The transmitted wave changes direction because its speed changes:

$$n_1 \sin\theta_1 = n_2 \sin\theta_2.$$

Going into a denser medium (higher $n$) bends the ray **toward** the normal.
Slide the second index and watch the refracted angle bend:

```plot
{"title": "Snell's law: refracted angle vs incidence (slide n2, n1=1)", "xLabel": "incidence angle (deg)", "yLabel": "refraction angle (deg)", "xRange": [0, 89], "yRange": [0, 90], "grid": true, "controls": [{"name": "n2", "range": [1, 2.5], "value": 1.5, "label": "second index n2"}], "functions": [{"expr": "deg(asin(clamp(sin(rad(x))/n2, -1, 1)))", "label": "refraction angle"}]}
```

## Total internal reflection

Going from dense to rare ($n_1 > n_2$), beyond the **critical angle**
$\theta_c = \arcsin(n_2/n_1)$ the wave cannot escape and reflects **completely**.
This traps light inside **optical fibers** and makes diamonds sparkle.

## Fresnel & normal incidence

The **Fresnel equations** give the reflected and transmitted fractions. At
**normal incidence** they simplify to a reflection coefficient

$$\Gamma = \frac{n_1 - n_2}{n_1 + n_2}, \qquad R = \Gamma^2, \qquad T = 1 - R.$$

Reflectance climbs as the index mismatch grows. Slide $n_2$:

```plot
{"title": "Normal-incidence reflectance vs index mismatch (slide n2, n1=1)", "xLabel": "second index n2", "yLabel": "reflectance R", "xRange": [1, 4], "yRange": [0, 0.4], "grid": true, "controls": [{"name": "n1", "range": [1, 2], "value": 1, "label": "first index n1"}], "functions": [{"expr": "((n1 - x)/(n1 + x))^2", "label": "R = ((n1-n2)/(n1+n2))^2"}]}
```

Glass ($n=1.5$) in air reflects ~4% per surface - which is why camera lenses get
**anti-reflection coatings** (a quarter-wave layer that cancels the reflection by
interference).

## Where this shows up

Snell and Fresnel run **fiber optics**, **lenses and coatings**, **radar cross
section** (stealth shaping), **fingerprint sensors** (frustrated total internal
reflection), and **impedance matching** of antennas (the same math as the
Advanced reflection-coefficient lesson).

```matlab
n1 = 1; n2 = 1.5;
theta2 = asind(n1*sind(30)/n2);   % refracted angle for 30 deg
R = ((n1-n2)/(n1+n2))^2;          % normal-incidence reflectance ~ 0.04
```

```python
import numpy as np
n1, n2 = 1, 1.5
theta2 = np.degrees(np.arcsin(n1*np.sin(np.radians(30))/n2))
R = ((n1-n2)/(n1+n2))**2          # ~ 0.04
```

**Next:** animate a wave yourself.
