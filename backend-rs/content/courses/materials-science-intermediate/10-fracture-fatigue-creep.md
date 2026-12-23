
# Fracture, fatigue & creep

Most service failures are not simple overload; they are progressive. Three
mechanisms dominate.

**Fracture.** A sharp crack concentrates stress. **Linear elastic fracture
mechanics** says a crack of length $a$ grows catastrophically when the **stress
intensity** reaches the material's **fracture toughness** $K_{IC}$:
$$K = Y\sigma\sqrt{\pi a} \ge K_{IC}.$$
This sets the **critical flaw size** a part can tolerate.

**Fatigue.** Cyclic loading far **below** yield grows cracks over many cycles.
The **S-N (Wöhler) curve** plots stress amplitude vs cycles to failure; steels
show an **endurance limit** below which life is effectively infinite:

```plot
{"title": "S-N fatigue curve: stress amplitude vs log cycles", "xLabel": "log10(cycles to failure)", "yLabel": "stress amplitude (MPa)", "xRange": [3, 8], "yRange": [100, 500], "grid": true, "functions": [{"expr": "550 - 60*x", "label": "S-N curve (endurance limit at high N)", "color": "#2563eb"}]}
```

**Creep.** At high temperature ($T > 0.4\,T_m$), materials deform slowly under
constant load. The steady-state creep rate is Arrhenius-and-stress dependent,
$\dot{\varepsilon}_s = A\,\sigma^n\exp(-Q_c/RT)$ — critical for turbine blades.

```python
import numpy as np
Y, KIC = 1.0, 50e6            # geometry factor, K_IC (Pa*sqrt(m)) for a steel
sigma  = 300e6                # applied stress, Pa
a_crit = (KIC / (Y * sigma))**2 / np.pi
print(f"critical crack length a_c = {a_crit*1e3:.2f} mm")
# inspection interval must catch cracks well below a_c
```

Designing against these means damage-tolerant sizing, stress-relief of
notches, and fatigue/creep life prediction — not just a static safety factor.

**Next:** test what you've learned.
