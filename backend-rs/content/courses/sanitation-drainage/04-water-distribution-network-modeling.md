# Water distribution network modeling

A distribution network is a graph of **nodes** (junctions where demand is
withdrawn) connected by **links** (pipes, pumps, valves). Sizing it by hand
is impractical beyond a few pipes, so engineers build a **hydraulic model** -
the industry-standard engine is **EPANET** (EPA), and most commercial tools
wrap it.

The model solves two conservation laws simultaneously across the whole
network:

- **Continuity at each node** - flow in equals flow out plus the demand
  withdrawn there.
- **Energy (head loss) along each pipe** - the drop in hydraulic head from
  one node to the next follows a friction equation, usually **Hazen-Williams**
  or **Darcy-Weisbach**.

The Hazen-Williams head loss for a pipe (SI form) is:

```text
Head loss along a pipe (Hazen-Williams, SI):
  hf = 10.67 * L * Q^1.852 / ( C^1.852 * D^4.87 )

where
  hf = head loss (m)
  L  = pipe length (m)
  Q  = flow (m3/s)
  C  = Hazen-Williams roughness coefficient (dimensionless)
  D  = internal diameter (m)

Typical C: new PVC/plastic ~ 150, cement-lined iron ~ 130, old iron ~ 100.
```

EPANET assembles one such equation per pipe plus one continuity equation per
node and iterates (gradient method) until heads and flows are consistent. The
outputs an engineer checks: **pressure at every node** (design target often
10 to 50 m of water column - too low fails service, too high bursts pipes)
and **velocity in every pipe** (target roughly 0.6 to 3.0 m/s - too slow lets
sediment settle, too fast erodes and hammers).

```mermaid
graph TD
    RES["Source reservoir fixed head"] --> N1["Junction node"]
    N1 --> N2["Junction node"]
    N1 --> N3["Junction node"]
    N2 --> N4["Junction node"]
    N3 --> N4
    N4 --> TANK["Storage tank"]
    N2 --> DEM["Demand withdrawn here"]
```

**Worked example - head loss in one main.** A PVC main carries Q = 0.05 m3/s
over L = 800 m, diameter D = 0.30 m, C = 150.

```text
hf = 10.67 * 800 * 0.05^1.852 / ( 150^1.852 * 0.30^4.87 )

  0.05^1.852  = 0.00453
  150^1.852   = 10930
  0.30^4.87   = 0.00293

hf = 10.67 * 800 * 0.00453 / ( 10930 * 0.00293 )
   = 38.66 / 32.02
   = 1.21 m

Velocity check: v = Q / A = 0.05 / (pi/4 * 0.30^2)
   = 0.05 / 0.0707 = 0.71 m/s  -> within 0.6 to 3.0 m/s, OK.
```

Remember: a network model is just continuity plus friction, solved
everywhere at once - you calibrate C against field pressures, then trust the
model to size pipes and site tanks.
