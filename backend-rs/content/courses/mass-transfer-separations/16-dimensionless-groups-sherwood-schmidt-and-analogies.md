# Dimensionless groups (Sherwood, Schmidt) and analogies

We almost never solve the boundary layer from first principles. Instead we
**correlate** mass transfer coefficients using **dimensionless groups** -
the same trick that gives Nusselt and Prandtl numbers for heat. Three
groups run the show for mass transfer.

```text
Sherwood number (dimensionless mass transfer coefficient):
  Sh = k_c . L / D_AB       (convective transfer / diffusive transfer)

Schmidt number (momentum diffusivity / mass diffusivity):
  Sc = nu / D_AB = mu / (rho . D_AB)

Reynolds number (inertial / viscous forces):
  Re = rho . u . L / mu
```

Correlations then take the form **Sh = f(Re, Sc)**, mirroring heat
transfer's **Nu = f(Re, Pr)**. A classic for flow past a sphere or a pipe:

```text
Frossling / Ranz-Marshall (single sphere):
  Sh = 2 + 0.6 . Re^0.5 . Sc^(1/3)

Read it as: Sh gives k_c once you know the flow (Re) and the fluid
properties (Sc). More turbulence (higher Re) -> higher Sh -> higher k_c.
```

The deep idea is the **transport analogy**: momentum, heat, and mass are
carried by the same eddies, so their transfer coefficients move together.
The **Chilton-Colburn analogy** links them through the **j-factors**:

```text
Chilton-Colburn analogy:
  j_D = j_H          ->     Sh / (Re . Sc^(1/3))  =  Nu / (Re . Pr^(1/3))

Practical payoff: measure or correlate HEAT transfer (Nu), and predict
MASS transfer (Sh) for the same geometry - just swap Pr for Sc. One
experiment, two coefficients.
```

A worked coefficient from a correlation:

```python
Re, Sc = 10000.0, 0.9        # air-like flow past a surface
D_AB = 2.0e-5                # m^2/s, gas diffusivity
L = 0.10                     # m, characteristic length
Sh = 0.023 * Re**0.8 * Sc**(1.0/3.0)   # Dittus-Boelter-type analogy form
kc = Sh * D_AB / L
print(round(Sh, 1), round(kc, 5))   # Sh ~ 43.3, kc ~ 0.0087 m/s
```

```mermaid
graph TD
    RE["Reynolds number flow regime"] --> SH["Sherwood number"]
    SC["Schmidt number fluid properties"] --> SH
    SH --> KC["Extract k_c from Sh"]
    NU["Nusselt number heat transfer"] --> ANALOGY["Chilton Colburn analogy"]
    ANALOGY --> SH
```

Remember: Sherwood is the dimensionless k_c, Schmidt is the momentum-to-mass
diffusivity ratio, correlations give Sh = f(Re, Sc), and transport
analogies let a heat-transfer measurement predict mass transfer.
