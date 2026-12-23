
# Boiling and condensation

Phase-change heat transfer achieves enormous coefficients because latent heat is
absorbed/released at nearly constant temperature. The **pool boiling curve**
(Nukiyama) plots heat flux against wall superheat $\Delta T_e = T_s - T_{sat}$:

- **Free convection** boiling at small superheat.
- **Nucleate** boiling — bubbles form at sites; the workhorse regime, very high
  flux, well predicted by the **Rohsenow correlation**.
- The **critical heat flux (CHF)** — the peak; exceeding it triggers...
- **Film boiling** — an insulating vapor blanket forms, flux drops and wall
  temperature can spike catastrophically (burnout).

Designers stay safely below CHF. **Condensation** (Nusselt's falling-film theory)
likewise gives large $h$; dropwise condensation beats filmwise.

```plot
{"title": "Pool boiling curve (heat flux vs wall superheat, schematic)", "xLabel": "wall superheat dT_e (relative)", "yLabel": "heat flux q'' (relative)", "xRange": [0.2, 6], "yRange": [0, 1.1], "grid": true, "functions": [{"expr": "exp(-0.5*(x-3)^2)", "label": "nucleate peak ~ CHF then film boiling", "color": "#dc2626"}]}
```

```python
import numpy as np
# Rohsenow nucleate pool boiling (water on a surface)
rho_l, rho_v, sigma = 957.9, 0.6, 0.0589
hfg, mu_l, cp_l, Pr_l = 2257e3, 279e-6, 4217.0, 1.76
Csf, n, g = 0.013, 1.0, 9.81
dTe = 10.0                       # superheat, K
qpp = mu_l*hfg*np.sqrt(g*(rho_l-rho_v)/sigma)*(cp_l*dTe/(Csf*hfg*Pr_l**n))**3
print(f"nucleate boiling flux = {qpp/1e3:.0f} kW/m2")
```

**Next:** solving conduction numerically when geometry is complex.
