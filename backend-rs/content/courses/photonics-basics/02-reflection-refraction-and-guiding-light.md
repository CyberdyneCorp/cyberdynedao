# Reflection, refraction and guiding light

When light hits a boundary between two materials, part **reflects** and part
**refracts** (bends). The bending is governed by **Snell's law**:

$$n_1 \sin\theta_1 = n_2 \sin\theta_2,$$

where $\theta$ is measured from the surface **normal**. Going from a slow medium
(high $n$) into a fast one (low $n$), the ray bends *away* from the normal - and
past a certain angle it cannot escape at all.

## Total internal reflection

When light travels from a denser medium toward a less dense one, there is a
**critical angle** beyond which it reflects completely back - **total internal
reflection (TIR)**:

$$\theta_c = \arcsin\!\left(\frac{n_2}{n_1}\right).$$

This is exactly how an **optical fiber** traps light: a high-index glass **core**
surrounded by a lower-index **cladding** keeps the light bouncing along the fiber
for kilometres. Slide the index ratio and watch the critical angle change:

```plot
{"title": "Critical angle for total internal reflection (slide index ratio)", "xLabel": "index ratio n2/n1", "yLabel": "critical angle (degrees)", "xRange": [0.5, 0.99], "yRange": [0, 90], "grid": true, "controls": [{"name": "ratio", "range": [0.6, 0.98], "value": 0.95, "label": "n2/n1 (cladding/core)"}], "functions": [{"expr": "deg(asin(x))", "label": "theta_c"}], "points": [{"xExpr": "ratio", "yExpr": "deg(asin(ratio))", "label": "selected", "color": "#dc2626", "size": 7}]}
```

## Refraction across an interface

The refracted angle follows directly from Snell's law as you tilt the incoming
ray. Going from glass ($n=1.5$) into air ($n=1.0$), the output angle grows faster
than the input until TIR kicks in:

```plot
{"title": "Snell refraction glass(1.5) to air(1.0): output angle vs input", "xLabel": "incident angle (degrees)", "yLabel": "refracted angle (degrees)", "xRange": [0, 41], "yRange": [0, 90], "grid": true, "functions": [{"expr": "deg(asin(1.5*sin(rad(x))))", "label": "refracted angle"}]}
```

```mermaid
flowchart LR
  SRC["light in core"] --> TIR["hits core/cladding boundary"]
  TIR -->|angle > theta_c| BOUNCE["total internal reflection"]
  BOUNCE --> GUIDE["light guided along fiber"]
```

```matlab
n1 = 1.5; n2 = 1.0;            % glass core, air
theta_c = asind(n2/n1);        % critical angle ~ 41.8 deg
theta1 = 20;                   % incident angle (deg)
theta2 = asind(n1/n2*sind(theta1));  % refracted angle
```

```python
import numpy as np
n1, n2 = 1.5, 1.0
theta_c = np.degrees(np.arcsin(n2/n1))   # ~41.8 deg
theta1 = 20.0
theta2 = np.degrees(np.arcsin(n1/n2*np.sin(np.radians(theta1))))
```

> **Real-world hook:** TIR is why a diamond sparkles, why a periscope works, and
> why the entire internet's backbone runs on hair-thin glass fibers. The same law
> designs camera lenses and eyeglasses.

**Next:** turning electricity into light - the LED.
