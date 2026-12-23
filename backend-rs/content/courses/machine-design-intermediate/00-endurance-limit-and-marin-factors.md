
# Endurance limit and Marin factors

The S-N curve from a polished lab specimen overstates the strength of a real
part. We start from the **uncorrected endurance limit**, estimated from the
ultimate strength:

$$S_e' \approx 0.5\,S_{ut} \quad (S_{ut} \le 1400\ \text{MPa}).$$

Then we *derate* it with the **Marin factors** to get the part's corrected
endurance limit:

$$S_e = k_a\,k_b\,k_c\,k_d\,k_e\,S_e',$$

where $k_a$ is surface finish, $k_b$ size, $k_c$ load type, $k_d$ temperature and
$k_e$ reliability. Each is below 1 — a rough, large, reliable part can lose half
its lab endurance limit.

```python
import numpy as np

Sut = 700.0                       # MPa
Se_prime = 0.5*Sut
ka = 4.51*Sut**-0.265             # machined surface (Shigley a,b)
kb = 0.85                         # size (medium shaft)
kc = 1.0                          # bending
kd = 1.0                          # room temperature
ke = 0.814                        # 99% reliability
Se = ka*kb*kc*kd*ke*Se_prime
print(f"Se' = {Se_prime:.0f} MPa, ka = {ka:.2f}, Se = {Se:.0f} MPa")
```

```plot
{"title": "Surface factor ka vs ultimate strength (machined)", "xLabel": "Sut (MPa)", "yLabel": "surface factor ka", "xRange": [300, 1400], "yRange": [0.5, 1], "grid": true, "functions": [{"expr": "4.51*x^(-0.265)", "label": "ka = a * Sut^b", "color": "#2563eb"}]}
```

The corrected $S_e$ is the foundation for every fatigue calculation that follows.

**Next:** combining mean and alternating stress — the failure criteria.
