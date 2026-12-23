# Stresses in soil and effective stress principle

The single most important idea in soil mechanics is **Terzaghi's
principle of effective stress**. The total stress at a depth is carried by
two things: the **soil skeleton** (grain-to-grain contact) and the **pore
water**. Only the part carried by the skeleton controls strength and
deformation.

```text
Effective stress principle
   sigma' = sigma - u

   sigma  = total vertical stress  (weight of everything above)
   u      = pore water pressure    (u = gamma_w * hw below the water table)
   sigma' = effective vertical stress  (carried by the grain skeleton)
```

Total stress is the accumulated weight of the overlying soil columns:

```text
sigma = sum( gamma_i * h_i )     (sum layer unit weight times thickness)
Above the water table use moist gamma; below, use saturated gamma_sat.
Pore pressure     u = gamma_w * (depth below water table),  gamma_w = 9.81 kN/m3
```

Worked example - a point 6 m deep, water table at the surface, saturated
sand gamma_sat = 20 kN/m3:

```text
sigma  = gamma_sat * z          = 20 * 6      = 120 kPa
u      = gamma_w * z             = 9.81 * 6    = 58.9 kPa
sigma' = sigma - u              = 120 - 58.9  = 61.1 kPa
```

Why it matters: raise the water table (u up) and sigma' falls - the soil
effectively weakens even though nothing was excavated. Pump the water down
(u falls) and sigma' rises, which is why over-pumping an aquifer causes
ground **subsidence**. Every strength and settlement calculation that
follows uses sigma', not sigma.

```mermaid
graph TD
    TOTAL["Total stress sigma"] --> SKEL["Carried by soil skeleton"]
    TOTAL --> PORE["Carried by pore water u"]
    SKEL --> EFF["Effective stress sigma prime"]
    PORE --> EFF
    EFF --> STRENGTH["Controls shear strength"]
    EFF --> SETTLE["Controls settlement"]
```

Remember: sigma' = sigma - u. Strength and settlement respond only to
effective stress, so tracking the pore pressure is everything.
