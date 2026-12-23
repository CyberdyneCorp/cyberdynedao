# Convective mass transfer and coefficients

When a fluid flows past a surface, mass transfer between the surface and
the bulk fluid is **convective**: bulk motion sweeps species toward and
away from a thin **boundary layer** near the wall, and molecular diffusion
carries them across that last thin film. Rather than solve the full
gradient, engineers lump it into a **mass transfer coefficient**.

The rate law looks just like Newton's law of cooling, but for mass:

```text
N_A = k_c * (C_A,s - C_A,bulk)

  N_A     = molar flux of A            [mol / (m^2 . s)]
  k_c     = convective mass transfer coefficient  [m / s]
  C_A,s   = concentration at the surface   [mol / m^3]
  C_A,bulk = concentration in the bulk fluid [mol / m^3]
```

The coefficient **k_c** bundles the messy boundary-layer physics into one
number. It grows with velocity, with diffusivity, and with anything that
thins the boundary layer (turbulence, small tubes). We rarely derive k_c;
we **correlate** it through the Sherwood number (covered later), which is
the dimensionless form of k_c.

The total rate scales with area, so real contactors maximize interfacial
area A per unit volume:

```text
Total molar transfer rate:
  W_A = k_c * A * (C_A,s - C_A,bulk)     [mol / s]

For a packed or sprayed contactor the area is huge and hard to measure, so
designers use a VOLUMETRIC coefficient k_c . a, where 'a' is interfacial
area per unit volume [m^2 / m^3], and work with (k_c . a) as one lumped
group.
```

A quick calculation of the transfer rate at a wetted wall:

```python
# Wall dissolving into a flowing liquid
kc = 2.0e-5          # m/s, convective mass transfer coefficient
A = 0.50             # m^2, contact area
Cs = 30.0            # mol/m^3, saturation at the surface
Cb = 5.0             # mol/m^3, bulk concentration
W = kc * A * (Cs - Cb)
print(W)             # 2.5e-4 mol/s  -> raise kc (velocity) or A to speed it
```

```mermaid
graph LR
    BULK["Flowing bulk fluid"] --> BL["Thin boundary layer"]
    BL --> SURF["Surface concentration"]
    KC["Coefficient k_c lumps the physics"] --> RATE["N equals k_c times driving force"]
    SURF --> RATE
    RATE --> AREA["Total rate scales with area"]
```

Remember: convective transfer packages the boundary layer into a
coefficient k_c, the flux is k_c times a concentration difference, and the
total rate is k_c times area times that difference - so more area and more
velocity mean more separation.
