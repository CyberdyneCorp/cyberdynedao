# Fire-fighting systems (hydrants, sprinklers)

Fire protection is a **dedicated, always-ready** water system, independent
of the domestic supply, with a **reserved volume** in the reservoir that
domestic use can never draw down. Two main active systems:

- **Hydrant/hose systems** (Brazil: **NBR 13714**) - a fire main feeds
  **hydrant boxes** with hose and nozzle on each floor, for firefighters
  or trained occupants. A **fire pump** guarantees pressure and flow.
- **Automatic sprinklers** (Brazil: **NBR 10897**, internationally NFPA 13)
  - pipes under the ceiling with heat-sensitive **sprinkler heads**. Each
  head opens **individually** when its glass bulb bursts at a set
  temperature, spraying only over the fire. Sprinklers control most fires
  with just a few heads - they do not all open at once.

Design centers on a **hydraulically most-demanding area** (the remote,
worst-case zone), a **design density** (L/min per m2), and a minimum
**residual pressure** at the farthest head or hydrant while flowing.

```mermaid
graph TD
    RES["Fire reserve volume"] --> FPUMP["Fire pump and jockey"]
    FPUMP --> RISER["Fire riser main"]
    RISER --> HYD["Hydrant hose boxes"]
    RISER --> SPR["Sprinkler branch lines"]
    SPR --> HEAD["Heat activated heads"]
    HEAD --> FIRE["Water only over the fire"]
```

**Worked example - fire reserve and sprinkler demand.**

```text
Sprinkler design (light hazard, NBR 10897 / NFPA 13):
  Design density d = 4.1 L/min per m2
  Design (remote) area A = 140 m2
  Sprinkler demand = d x A = 4.1 x 140 = 574 L/min

Add an inside hose allowance: +100 L/min
Total design flow Q = 574 + 100 = 674 L/min = 40.4 m3/h

Required duration (light hazard): 30 min minimum
Fire reserve = Q x t = 674 L/min x 30 min = 20220 L, about 20.2 m3

This 20.2 m3 is RESERVED at the bottom of the tank - the domestic outlet
sits above it so everyday use can never consume the fire reserve.
Minimum residual pressure at the hydraulically remote head: about 100 kPa
(1.0 bar) while flowing.
```

Remember: fire water is **reserved and independent**, sprinkler heads open
**one at a time** over the fire, and you size for the **remote worst-case
area** at a minimum flowing pressure.
