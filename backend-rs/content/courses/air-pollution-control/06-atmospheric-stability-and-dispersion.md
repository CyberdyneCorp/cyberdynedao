# Atmospheric stability and dispersion

Once emitted from a stack, a plume is carried downwind and spread by
turbulence. **Atmospheric stability** governs how fast it spreads. The
classic **Pasquill-Gifford stability classes** run from A (very unstable,
strong daytime mixing) through D (neutral) to F (very stable, calm
night). Each class maps to dispersion coefficients.

The workhorse model is the **Gaussian plume equation**, which assumes the
downwind concentration spreads as a normal distribution in the crosswind
(y) and vertical (z) directions:

```text
Gaussian plume (continuous point source, with ground reflection):

  C(x,y,z) = ( Q / (2*pi*u*sigma_y*sigma_z) )
             * exp( -y^2 / (2*sigma_y^2) )
             * [ exp( -(z-H)^2 / (2*sigma_z^2) )
               + exp( -(z+H)^2 / (2*sigma_z^2) ) ]

  C       = concentration (g/m^3)
  Q       = source strength (g/s)
  u       = wind speed at stack height (m/s)
  sigma_y, sigma_z = dispersion coefficients (m), depend on x and stability
  H       = effective stack height (m) = physical height + plume rise
  y, z    = crosswind and vertical distance from plume centerline
```

For the **ground-level centerline** (y = 0, z = 0), it simplifies to:

```text
  C(x,0,0) = ( Q / (pi*u*sigma_y*sigma_z) ) * exp( -H^2 / (2*sigma_z^2) )
```

Two design levers fall straight out of this: a **taller effective stack H**
sharply lowers ground concentration, and **higher wind speed u** dilutes
the plume. Plume rise itself (from buoyancy and momentum) adds to the
physical height and is often estimated with **Briggs equations**.

Regulatory practice uses computer models built on this physics - **AERMOD**
is the US EPA preferred steady-state Gaussian model - to demonstrate
compliance with ambient standards.

```mermaid
graph LR
    STACK["Stack emission Q"] --> RISE["Plume rise adds to height"]
    RISE --> H["Effective height H"]
    STAB["Stability class A to F"] --> SIG["Dispersion coefficients"]
    WIND["Wind speed u"] --> DISP["Downwind dilution"]
    H --> DISP
    SIG --> DISP
    DISP --> GLC["Ground level concentration"]
```

Remember: the Gaussian plume ties source strength, wind, stability, and
stack height into one estimate of downwind concentration - the equation
behind most permit calculations.
