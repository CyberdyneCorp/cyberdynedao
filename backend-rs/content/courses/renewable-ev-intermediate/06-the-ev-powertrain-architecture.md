# The EV powertrain architecture

An electric vehicle is, electrically, a battery feeding a motor through power
electronics — the same DC-bus-and-inverter pattern as a renewable plant, packaged
for the road. The core chain is **battery → inverter → motor**:

```mermaid
flowchart LR
    BATT[Traction battery<br/>~400/800 V DC] --> BMS[Battery management<br/>system]
    BATT --> INV[Traction inverter<br/>DC to 3-phase AC]
    INV --> MOT[Electric motor<br/>PMSM / induction]
    MOT --> GB[Single-speed<br/>reduction gear] --> WHEEL[Wheels]
    MOT -. regenerative braking .-> INV
    INV -. recovered energy .-> BATT
    DCDC[DC-DC converter] --> AUX[12 V auxiliaries]
    BATT --> DCDC
```

**The pieces**
- **Traction battery** — a high-voltage pack (commonly 400 V, increasingly
  800 V). Higher voltage = lower current for the same power, so thinner cables
  and faster charging.
- **Traction inverter** — converts pack DC into the **3-phase AC** the motor
  needs, and controls torque by shaping current ($d$-$q$ / **field-oriented
  control**). This is the powertrain's brain.
- **Electric motor** — usually a **PMSM** (permanent-magnet synchronous) for
  efficiency, or an induction machine. Flat torque from zero RPM is why EVs
  launch instantly; a single reduction gear replaces the multi-speed gearbox.
- **Regenerative braking** — running the motor as a generator turns braking
  energy back into the battery, the energy arrows reversed.

So the renewable inverter and the EV inverter are the *same machine* doing
opposite jobs — one feeds the grid, one feeds a motor.

**Next:** putting energy back into the pack — charging.
