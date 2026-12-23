
# Spur gear bending and contact stress

A spur gear tooth has two failure modes. **Bending fatigue** at the tooth root
is governed by the modified Lewis / AGMA equation:

$$\sigma_b = \frac{W_t\,K_v\,K_o}{F\,m\,Y},$$

where $W_t$ is the transmitted tangential load, $m$ the module, $F$ the face
width, $Y$ the Lewis form factor and $K_v,K_o$ dynamic and overload factors.
**Surface (contact) fatigue** — pitting — follows the Hertzian AGMA contact
stress:

$$\sigma_c = C_p\sqrt{\frac{W_t\,K_v}{F\,d_p\,I}},$$

with $C_p$ an elastic coefficient and $I$ a geometry factor. The tangential load
itself comes from the power and pitch-line velocity, $W_t = P/V$.

```python
import numpy as np

P = 15e3                # W transmitted power
n_rpm = 1200            # pinion speed
dp = 0.075              # m pitch diameter
V = np.pi*dp*n_rpm/60   # m/s pitch-line velocity
Wt = P/V                # N tangential load
m = 0.004               # module (m)
F = 0.040               # face width (m)
Y = 0.34                # Lewis form factor (~20 teeth)
Kv, Ko = 1.3, 1.25
sigma_b = Wt*Kv*Ko/(F*m*Y)/1e6
print(f"Wt = {Wt:.0f} N, bending stress sigma_b = {sigma_b:.1f} MPa")
```

```plot
{"title": "Tooth bending stress vs face width (fixed load)", "xLabel": "face width F (mm)", "yLabel": "bending stress sigma_b (MPa)", "xRange": [10, 60], "yRange": [0, 300], "grid": true, "functions": [{"expr": "3000/x", "label": "sigma_b ~ 1 / F", "color": "#dc2626"}]}
```

Design checks **both** modes against the gear material's allowable bending and
contact strengths; pitting often governs hardened gears.

**Next:** clamping it all together — bolted joints and preload.
