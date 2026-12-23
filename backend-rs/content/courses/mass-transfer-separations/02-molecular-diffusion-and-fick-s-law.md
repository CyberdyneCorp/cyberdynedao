# Molecular diffusion and Fick's law

**Molecular diffusion** is the net movement of a species caused by its own
random molecular motion, from a region of high concentration to low. No
stirring, no bulk flow - just the statistics of many molecules wandering.
Given a concentration gradient, more molecules step down the hill than up
it, and a **net flux** results.

**Fick's first law** puts a number on it. In one dimension, the molar flux
of species A relative to the mixture is proportional to its concentration
gradient:

```text
J_A = -D_AB * (dC_A / dz)

  J_A   = molar flux of A            [mol / (m^2 . s)]
  D_AB  = diffusion coefficient of A in B   [m^2 / s]
  dC_A/dz = concentration gradient of A     [mol / m^3 / m]

The minus sign: flux points DOWN the gradient (high to low).
```

The **diffusion coefficient** D_AB (or diffusivity) is the material
property that sets the pace. Order-of-magnitude values are worth
memorizing because they explain a lot:

- Gases:   D roughly 1e-5 m^2/s   (fast - molecules are far apart)
- Liquids: D roughly 1e-9 m^2/s   (about 10,000x slower)
- Solids:  D roughly 1e-12 m^2/s or less (glacial)

For gases the **Chapman-Enskog** theory predicts D_AB rising with
temperature (about T^1.5 to T^1.75) and falling with pressure. For liquids
the **Stokes-Einstein** relation ties D to temperature over viscosity.

A worked estimate - how far does a molecule diffuse in time t? The
characteristic distance scales as the square root of D times t:

```text
Liquid, D = 1e-9 m^2/s, over t = 100 s:
  x ~ sqrt(D . t) = sqrt(1e-9 * 100) = sqrt(1e-7) = 3.2e-4 m = 0.32 mm

Diffusion alone moves things a fraction of a millimeter in a minute or
two - which is exactly why real equipment relies on convection, not just
molecular diffusion, to move mass over useful distances.
```

```mermaid
graph LR
    HI["High concentration region"] --> GRAD["Concentration gradient"]
    GRAD --> RANDOM["Random molecular motion"]
    RANDOM --> NET["Net flux down the gradient"]
    NET --> LO["Low concentration region"]
    DAB["Diffusivity D sets the pace"] --> NET
```

Remember: Fick's law says flux equals diffusivity times the gradient,
pointing downhill - and molecular diffusion alone is slow, which motivates
everything that follows.
