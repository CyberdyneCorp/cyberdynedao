# Sanitary sewage and venting

The **sanitary sewage** system carries wastewater and human waste away by
**gravity**, kept separate from rainwater. In Brazil it follows
**NBR 8160**. The chain runs: fixture -> **trap** -> branch drain ->
**stack** (vertical) -> building drain -> the public sewer or a septic
system.

Two ideas make it safe:

- **Water-sealed traps** - the U-bend under every fixture holds a plug of
  water that blocks **sewer gases** (and odors, insects) from entering the
  room. Protecting that seal is the whole game.
- **Venting** - a parallel network of vent pipes open to the atmosphere.
  When a slug of water rushes down a stack it can push or pull air,
  creating pressure swings that would **siphon the trap seals dry**. Vents
  admit air so pressure stays near atmospheric and seals survive.

Drains flow **partly full** by design so air can move above the water,
which is why slope and diameter, not pressure, drive the sizing.

```mermaid
graph TD
    FIX["Fixture"] --> TRAP["Water sealed trap"]
    TRAP --> BR["Branch drain"]
    BR --> STACK["Soil stack"]
    VENT["Vent to atmosphere"] --> STACK
    STACK --> DRAIN["Building drain"]
    DRAIN --> SEWER["Public sewer or septic"]
```

**Worked example - sizing a horizontal branch by fixture units.** Drainage
is sized in **fixture units (FU)**, a dimensionless discharge weight per
fixture. Sum the FU on a branch and read the minimum diameter from the
code table.

```text
Fixtures on one bathroom branch (typical NBR 8160 weights):
  Lavatory (washbasin)   1 FU
  Shower                 2 FU
  Toilet (WC)            6 FU  (WC discharges to the soil stack directly)
  Bidet                  1 FU
Total on the wastewater branch (excluding WC): 1 + 2 + 1 = 4 FU

Table lookup: up to 6 FU -> minimum 50 mm horizontal branch.
The toilet needs its own 100 mm connection to the stack.
Minimum slope for a 100 mm drain: about 1 percent (1 cm per metre).
```

Remember: sewage flows downhill on slope, traps keep the gases out, and
**vents keep the traps from being siphoned dry**.
