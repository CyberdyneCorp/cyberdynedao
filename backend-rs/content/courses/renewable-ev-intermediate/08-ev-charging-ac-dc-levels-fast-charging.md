# EV charging: AC/DC levels & fast charging

Charging splits on one question: **where does AC become DC?** The battery only
takes DC, so the **rectifier** is either onboard the car or in the charger.

**AC charging (onboard charger).** The wall delivers AC; the car's **onboard
charger (OBC)** rectifies it. Power is limited by the OBC (typically 7–22 kW) —
fine overnight at home or at work.
- **Level 1** — a normal household socket, ~1.4–2 kW (very slow).
- **Level 2** — 240 V / dedicated circuit, ~7–22 kW (the home/workplace default).

**DC fast charging (off-board).** A big roadside charger does the AC→DC
conversion itself and pushes DC straight into the pack, bypassing the OBC.
Power runs 50 kW to 350 kW+, taking a pack from 10→80% in 15–40 minutes.

```mermaid
flowchart LR
    subgraph AC charging
      G1[Grid AC] --> EVSE[Wall box / EVSE]
      EVSE --> OBC[Onboard charger<br/>AC to DC] --> B1[Battery]
    end
    subgraph DC fast charging
      G2[Grid AC] --> DCFC[DC fast charger<br/>AC to DC off-board]
      DCFC --> B2[Battery]
    end
```

**Standards.** **CCS** (Combined Charging System) is dominant in Europe and North
America, **NACS** (Tesla's connector) is spreading in the US, **CHAdeMO** is
legacy/Japan, and **GB/T** is China's. They differ in connector and protocol but
share the AC-vs-DC split above.

**Why charging tapers.** Fast charging is fastest at low SoC; near full, the BMS
*throttles current* to protect the cells — which is why "10→80%" is the quoted
figure, not 0→100%.

**Next:** the system that guards the pack — the BMS.
