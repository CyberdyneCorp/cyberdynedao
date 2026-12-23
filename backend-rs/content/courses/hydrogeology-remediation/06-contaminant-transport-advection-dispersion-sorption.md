# Contaminant transport (advection, dispersion, sorption)

Once a dissolved contaminant enters groundwater, three processes govern how
it moves and spreads:

- **Advection** - the contaminant is carried along with the flowing water at
  the average seepage velocity v. This is the bulk motion of the plume.
- **Dispersion** - the plume spreads out longitudinally and transversely as
  water threads through pores at different speeds and paths (mechanical
  dispersion) plus molecular diffusion. Dispersion smears sharp fronts into
  gradual ones and dilutes peak concentrations.
- **Sorption (retardation)** - the contaminant partitions between water and
  the solid aquifer grains. Time spent stuck to solids means the contaminant
  front lags behind the water. This is quantified by the **retardation
  factor R**.

The one-dimensional **advection-dispersion equation (ADE)** ties these
together:

```text
Advection-dispersion-reaction equation (1-D):
    R * dC/dt = D * d2C/dx2  -  v * dC/dx  -  R * lambda * C

    C  = concentration            v = seepage velocity
    D  = dispersion coefficient   lambda = decay rate (1/time)
    R  = retardation factor

Linear sorption and retardation:
    Kd = Koc * foc              (partition coefficient, L/kg)
    R  = 1 + (rho_b / n_e) * Kd

Worked retardation example (benzene-like solute):
    Koc = 60 L/kg,  foc = 0.002  ->  Kd = 60 * 0.002 = 0.12 L/kg
    bulk density rho_b = 1.8 kg/L,  effective porosity n_e = 0.30
    R = 1 + (1.8 / 0.30) * 0.12 = 1 + 6.0 * 0.12 = 1.72
The contaminant front moves at v / R = 1 / 1.72 = 0.58 times the water
velocity - about 42 percent slower than the groundwater itself.
```

Sorption depends strongly on the fraction of organic carbon (**foc**) in the
soil: more organic matter means more retardation for hydrophobic organics.
A retardation factor of 1 means the solute is conservative (moves with the
water, like chloride); values above 1 mean it is delayed.

A special complication is **NAPL** (non-aqueous phase liquid): fuels and
solvents that do not dissolve readily. **LNAPLs** (gasoline) are lighter than
water and float on the water table; **DNAPLs** (chlorinated solvents like
TCE/PCE) are denser and sink, pooling on aquitards - a long-term source that
slowly dissolves and feeds the plume for years.

```mermaid
graph LR
    SOURCE["Contaminant source"] --> ADV["Advection carries plume"]
    ADV --> DISP["Dispersion spreads and dilutes"]
    DISP --> SORB["Sorption retards the front"]
    SORB --> PLUME["Dissolved plume downgradient"]
    NAPL["DNAPL sinks to aquitard"] --> SOURCE
```

Remember: advection sets the speed and direction, dispersion spreads and
dilutes, and sorption slows the front - together they shape every plume.
