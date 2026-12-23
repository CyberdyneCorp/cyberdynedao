# Filtration and sedimentation

Once you have made a solid, you have to **separate it from the liquid**.
Two mechanical operations do this. **Filtration** forces the slurry
through a **medium** (cloth, screen, membrane) that holds back solids as a
**cake** and lets the **filtrate** pass. **Sedimentation** lets gravity
pull the denser solids down through the liquid so the clear liquid
overflows the top.

Filtration is governed by flow through the growing cake. As the cake
thickens, resistance rises and the flow slows. The **cake filtration
equation** relates filtrate volume, pressure drop and time:

```text
Constant-pressure cake filtration (per unit area):
  dt/dV = (mu / (A^2 * dP)) * (alpha * c * V + A * Rm)

  alpha = specific cake resistance   c = solids per volume filtrate
  Rm = medium resistance             dP = pressure drop

Integrating gives a straight line of t/V versus V:
  t/V = [ mu*alpha*c / (2*A^2*dP) ] * V + [ mu*Rm / (A*dP) ]

Plot t/V against V from a lab test; the slope gives alpha (cake
resistance) and the intercept gives Rm. Those two numbers scale the test
straight up to a full-size filter of area A.
```

For sedimentation, the key number is the **settling velocity** of a
particle. In the slow (Stokes) regime a sphere settles at:

```text
Stokes settling velocity:
  v = (rho_s - rho_l) * g * d^2 / (18 * mu)

Example: d = 50 um, rho_s = 2500, rho_l = 1000 kg/m3, mu = 0.001 Pa s
  v = (1500) * 9.81 * (50e-6)^2 / (18 * 0.001)
    = 1500 * 9.81 * 2.5e-9 / 0.018 = 0.0020 m/s

A thickener or clarifier must have enough surface area that the upflow of
liquid is slower than this settling velocity, or particles carry over.
```

```mermaid
graph TD
    SLURRY["Feed slurry"] --> SPLIT["Solid liquid separation"]
    SPLIT --> FILT["Filtration through medium"]
    FILT --> CAKE["Cake retained"]
    FILT --> FILTRATE["Clear filtrate"]
    SPLIT --> SETTLE["Sedimentation by gravity"]
    SETTLE --> UNDER["Thickened underflow"]
    SETTLE --> OVER["Clarified overflow"]
```

Remember: filtration retains a cake whose resistance grows with thickness
(get alpha and Rm from a lab t/V plot), while sedimentation separates by
settling velocity, so a clarifier is sized to keep liquid upflow below it.
