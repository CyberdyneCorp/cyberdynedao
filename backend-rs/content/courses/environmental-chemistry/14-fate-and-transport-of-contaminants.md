# Fate and transport of contaminants

**Fate and transport** ties the whole course together: once a contaminant
is released, where does it go and what happens to it on the way?
**Transport** is the physical movement; **fate** is the chemical and
biological transformation. Three processes move a contaminant, and one
class of processes removes it.

The transport processes:

- **Advection** - bulk movement with the flowing water or air. The plume
  travels at the fluid velocity.
- **Dispersion and diffusion** - spreading that smears and dilutes the
  plume around the advective centre.
- **Sorption** - retardation (from the earlier lesson), slowing the
  reactive fraction relative to the fluid.

The removal processes - **degradation** - include biodegradation,
hydrolysis, and photolysis, often modelled as first-order decay.

In **groundwater**, advection follows **Darcy's law**, and the governing
equation is advection-dispersion with retardation and decay:

```text
Darcy flux:      q = -K * dh/dx        (K = hydraulic conductivity)
Seepage velocity: v = q / theta        (theta = porosity)

Advection-dispersion-reaction (1D):
  R * dC/dt = D * d2C/dx2  -  v * dC/dx  -  R * k * C
    R = retardation factor, D = dispersion coefficient, k = decay rate

First-order decay half-life:  t_half = ln(2) / k
```

In the **atmosphere**, a continuous release from a stack disperses as a
**Gaussian plume** - advected downwind, spreading in the crosswind and
vertical directions:

```text
Gaussian plume, ground-level centreline concentration:
  C(x) = Q / (pi * u * sy * sz) * exp( -H^2 / (2*sz^2) )

    Q  = emission rate (g/s)          u  = wind speed (m/s)
    H  = effective stack height (m)   sy, sz = dispersion coefficients
         that grow with downwind distance and atmospheric stability
```

Higher wind speed and a taller stack lower ground-level concentrations;
stable air (a temperature inversion) traps pollutants and raises them.

```mermaid
graph LR
    SOURCE["Contaminant source"] --> ADV["Advection moves with flow"]
    ADV --> DISP["Dispersion spreads and dilutes"]
    DISP --> SORB["Sorption retards reactive fraction"]
    SORB --> DEG["Degradation removes mass"]
    DEG --> RECEPTOR["Concentration at the receptor"]
```

These are the equations inside the standard models: MODFLOW and MT3D for
groundwater, AERMOD for air, QUAL2K for rivers. They all balance the same
four ideas - advection, dispersion, sorption, degradation.

Remember: transport is advection plus dispersion (with sorption slowing
the reactive part); fate is degradation removing mass. Darcy's law drives
groundwater, the Gaussian plume drives air, and the answer is always the
concentration that reaches a receptor.
