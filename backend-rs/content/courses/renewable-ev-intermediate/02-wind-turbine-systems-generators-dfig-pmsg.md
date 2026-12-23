# Wind turbine systems & generators (DFIG, PMSG)

Wind turbines are nearly always **variable speed** — the rotor must speed up and
slow down to track the wind and stay near the optimal $C_p$. Two generator
architectures dominate.

**DFIG — Doubly-Fed Induction Generator.** The stator connects straight to the
grid; the rotor connects through a **partial** power converter (~30% of rated
power). That small converter is the cost win — but it needs a gearbox and slip
rings, and rides through grid faults poorly.

**PMSG — Permanent-Magnet Synchronous Generator.** Permanent magnets on the
rotor; the **full** output passes through a back-to-back converter. This allows a
**direct-drive** (gearbox-free) design and clean grid behaviour, at the cost of a
larger, pricier converter and rare-earth magnets. It dominates modern offshore
turbines.

```mermaid
flowchart LR
    W[Rotor blades] --> G1[Gearbox]
    G1 --> DFIG[DFIG]
    DFIG -- stator --> GRID[Grid]
    DFIG -- rotor --> PC[Partial converter ~30%]
    PC --> GRID
    W -.direct drive.-> PMSG[PMSG]
    PMSG --> FC[Full converter 100%] --> GRID
```

Both let the turbine decouple rotor speed from grid frequency, so the blades can
sit at the **optimal tip-speed ratio** while the converter delivers fixed-
frequency AC. The trade is classic: **DFIG** = cheaper converter, more mechanics;
**PMSG** = more power electronics, fewer mechanics and better fault ride-through.

**Next:** the power converters that make all this possible.
