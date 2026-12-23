# Tension members

A **tension member** is pulled along its axis - a truss bottom chord, a
bracing tie, a hanger. It is the simplest member to understand because it
has no stability problem: you cannot buckle something you are stretching.
Its capacity is pure material strength - but with a catch at the
connections.

Two limit states govern, and you take the **smaller**:

1. **Yielding of the gross section** - the whole member stretching
   plastically. Capacity uses the **gross area** A_g and yield strength:

   `N_pl,Rd = A_g * f_y / gamma_M0`   (Eurocode, with gamma_M0 = 1.0)

2. **Rupture of the net section** - fracture through the line of bolt
   holes, where the cross-section is reduced. Capacity uses the **net
   area** A_net and the ultimate strength f_u (with a larger safety
   factor because fracture is brittle and gives no warning):

   `N_u,Rd = 0.9 * A_net * f_u / gamma_M2`   (gamma_M2 = 1.25)

The **net area** is the gross area minus the material removed by holes on
the critical failure line:  `A_net = A_g - (n_holes * d_hole * t)`.

A subtlety at connections is **shear lag**: if only part of the section
is connected (e.g. an angle bolted through one leg only), the force
cannot spread uniformly, so an **effective net area** `A_eff = U * A_net`
is used, with a reduction factor U < 1. Connect more of the section to
raise U.

```mermaid
graph TD
    N["Axial tension force"] --> GROSS["Gross section yielding"]
    N --> NET["Net section rupture at holes"]
    GROSS --> AG["Uses A_g and f_y"]
    NET --> AN["Uses A_net and f_u"]
    NET --> LAG["Shear lag reduces to A_eff"]
    AG --> MIN["Design capacity is the smaller"]
    AN --> MIN
```

Worked example - a bolted flat tie, grade S275:

```text
Flat bar 200 mm wide x 12 mm thick, grade S275:
    f_y = 275 MPa,  f_u = 430 MPa
Connection: two M20 bolts across the width in one line.
    Standard hole diameter d_hole = 22 mm (20 mm bolt + 2 mm clearance)

Gross area:
    A_g   = 200 * 12 = 2400 mm^2
Net area (subtract two holes on the failure line):
    A_net = 2400 - 2 * 22 * 12 = 2400 - 528 = 1872 mm^2

1) Gross yielding:
    N_pl,Rd = A_g * f_y / gamma_M0 = 2400 * 275 / 1.0
            = 660 000 N = 660 kN
2) Net rupture:
    N_u,Rd  = 0.9 * A_net * f_u / gamma_M2
            = 0.9 * 1872 * 430 / 1.25 = 579 700 N approx 580 kN

Design tension resistance = min(660, 580) = 580 kN  -> net section governs.
```

Remember: a tension member cannot buckle, so it is governed by the
smaller of gross-section yield and net-section rupture - and the holes
you drill to connect it are usually what decides.
