# Aeration, agitation and oxygen transfer

For aerobic cultures, **oxygen is usually the limiting reactant**, and it
is hard to supply: oxygen is only sparingly soluble in water (about
7 mg/L in equilibrium with air at 30 C). A dense culture can consume the
dissolved oxygen in seconds, so you must transfer it from bubbles into the
liquid continuously.

The rate of **oxygen transfer (OTR)** from gas to liquid is:

```text
Oxygen transfer rate:

  OTR = kLa * (C_star - C_L)

  kLa     = volumetric mass-transfer coefficient (per hour)
  C_star  = dissolved O2 in equilibrium with the gas (saturation)
  C_L     = actual dissolved O2 in the broth

The oxygen uptake rate by cells:  OUR = qO2 * X

At steady state you need:  OTR >= OUR
```

The engineer's job is to make **kLa** big enough. kLa rises with **gas
flow rate**, with **agitation power per unit volume** (smaller bubbles,
more interfacial area, thinner films), and it drops in viscous or
coalescing broths. Faster/bigger impellers raise kLa but also raise
**shear** (which can damage fragile mammalian or mycelial cells) and heat
input - a real design trade-off.

Worked example: a culture needs `OUR` = 80 mmol O2/(L.h). With
`C_star` = 0.24 mmol/L and holding `C_L` = 0.04 mmol/L, the required
coefficient is

```text
  kLa = OUR / (C_star - C_L)
      = 80 / (0.24 - 0.04)
      = 80 / 0.20
      = 400 per hour
```

so the aeration and agitation must be set to deliver kLa of at least
400/h. Dissolved oxygen is measured with a **DO probe** and often held at
setpoint by a control loop that ramps stirrer speed or air flow.

```mermaid
graph LR
    AIR["Air sparged as bubbles"] --> FILM["Gas liquid film"]
    STIR["Agitation raises kLa"] --> FILM
    FILM --> DO["Dissolved oxygen C_L"]
    DO --> CELLS["Cells consume OUR"]
    DO --> PROBE["DO probe"]
    PROBE --> LOOP["Control stirrer and air"]
    LOOP --> STIR
```

Remember: oxygen transfer is often the bottleneck of aerobic culture -
size the system so OTR = kLa times the driving force meets or exceeds the
cells' oxygen uptake.
