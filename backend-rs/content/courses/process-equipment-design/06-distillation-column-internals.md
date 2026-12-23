# Distillation column internals

A distillation column separates by repeatedly contacting rising vapour
with falling liquid so the light component enriches upward. The process
design (from a **McCabe-Thiele** diagram or a rigorous simulation) gives
you the number of theoretical stages and the internal vapour and liquid
loads. **Equipment design** turns that into the physical column: the
**internals** that make the contact happen and the **diameter** that
carries the traffic.

Two families of internals:

- **Trays** (sieve, valve, bubble-cap) - horizontal plates the liquid
  crosses while vapour bubbles up through it. Good for high liquid loads,
  fouling service and where you need to draw off side streams.
- **Packing** (random rings or structured sheets) - a bed the liquid
  trickles down and vapour rises through. Lower pressure drop per stage;
  favoured for vacuum service and for revamps that need more capacity in
  the same shell. Packing efficiency is quoted as **HETP** (height
  equivalent to a theoretical plate).

Real stages fall short of theoretical ones, so:

```text
Actual trays  = theoretical stages / overall tray efficiency
  e.g. 20 theoretical stages, efficiency 0.65 -> 31 actual trays

Packed height = theoretical stages * HETP
  e.g. 20 stages * 0.45 m HETP = 9.0 m of packing
```

The **diameter** is set by vapour capacity - too high a vapour velocity
entrains liquid upward (**flooding**), too low and trays weep. A common
capacity method uses the **Souders-Brown** equation:

```text
Flooding-limited vapour velocity (Souders-Brown):

    u_max = C_sb * sqrt((rho_L - rho_V) / rho_V)

Then size the diameter for a fraction of flooding (say 80 percent):

    Volumetric vapour flow  Qv = m_V / rho_V
    Required area  A = Qv / (0.80 * u_max)
    Diameter       D = sqrt(4 * A / pi)

Worked example:
  m_V = 3.0 kg/s,  rho_V = 2.0 kg/m3,  rho_L = 640 kg/m3
  C_sb = 0.09 m/s
  u_max = 0.09 * sqrt((640 - 2) / 2) = 0.09 * 17.86 = 1.61 m/s
  Qv    = 3.0 / 2.0 = 1.5 m3/s
  A     = 1.5 / (0.80 * 1.61) = 1.16 m2
  D     = sqrt(4 * 1.16 / pi) = 1.22 m
```

```mermaid
graph TD
    STAGES["Theoretical stages from process design"] --> CHOICE["Choose trays or packing"]
    CHOICE --> HEIGHT["Height from tray efficiency or HETP"]
    LOADS["Vapour and liquid loads"] --> VMAX["Flooding velocity Souders-Brown"]
    VMAX --> DIA["Diameter at a fraction of flooding"]
    HEIGHT --> COLUMN["Column shell height and diameter"]
    DIA --> COLUMN
```

Remember: process design gives stages and loads; equipment design chooses
trays or packing for the height and sizes the diameter to stay safely
below flooding.
