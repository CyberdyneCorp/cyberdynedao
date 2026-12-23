# Atmospheric dispersion modeling (AERMOD)

To predict pollutant concentrations downwind of a stack, you model how the
**plume** is carried by the wind (**advection**) and spread by turbulence
(**dispersion**). The foundational model is the **Gaussian plume**: the
plume cross-section is bell-shaped in the horizontal and vertical, spreading
as it travels.

```text
Gaussian plume (ground-level, continuous point source):
  C(x,y,z) = Q / (2*pi*u*sy*sz)
             * exp(-y^2 / (2*sy^2))
             * [ exp(-(z-H)^2/(2*sz^2)) + exp(-(z+H)^2/(2*sz^2)) ]

  Q  = emission rate (g/s)
  u  = wind speed at stack height (m/s)
  H  = effective stack height = physical height + plume rise
  sy, sz = horizontal and vertical dispersion coefficients (grow with x)

Max ground-level concentration under the plume centerline (y=0, z=0):
  C = Q / (pi*u*sy*sz) * exp(-H^2 / (2*sz^2))
```

The dispersion coefficients `sy` and `sz` grow with downwind distance and
depend on **atmospheric stability** - unstable (sunny, turbulent) air
disperses a plume quickly; stable (calm, night) air keeps it tight and can
produce high ground concentrations far downwind. Older models used the
**Pasquill-Gifford stability classes** (A to F) to pick these coefficients.

**AERMOD** is the EPA's current regulatory air-dispersion model. It keeps
the steady-state Gaussian form but replaces the crude stability classes with
modern **boundary-layer physics** - it characterizes turbulence from actual
meteorology and handles terrain, building downwash, and deposition. AERMOD
is what permit applications in the US use to show a source will meet the
National Ambient Air Quality Standards.

```mermaid
graph LR
    STACK["Stack emission Q"] --> RISE["Plume rise effective height H"]
    RISE --> WIND["Advection by wind u"]
    WIND --> DISP["Dispersion sy and sz"]
    STAB["Atmospheric stability"] --> DISP
    DISP --> CONC["Ground level concentration"]
    CONC --> STD["Compare to air quality standard"]
```

Remember: a plume is advected by the wind and spread by turbulence; the
Gaussian equation captures that, stability sets how fast it spreads, and
AERMOD grounds the same form in real boundary-layer meteorology.
