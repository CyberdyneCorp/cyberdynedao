# Applications & a full board bring-up workflow

This final lesson ties the whole track to **real products** and to the day every
hardware engineer dreads and loves: **bring-up**, when the first boards arrive.

## Real boards, real constraints

| Product | The PCB challenge that dominates |
|---------|----------------------------------|
| **Smartphone** | HDI stackup, blind/buried vias, RF antenna isolation, brutal space and thermal limits |
| **DDR memory module** | length matching to picoseconds, controlled differential impedance, PDN for the controller |
| **Switching power supply** | thermal copper pours, tight switching loops to cut EMI, creepage/clearance for safety |
| **Motor driver / EV inverter** | heavy copper for current, thermal vias and heatsinks, isolation between power and control |
| **IoT sensor node** | tiny 2/4-layer board, integrated antenna, ultra-low-power layout, cost-driven DFM |
| **Server / GPU board** | 12+ layers, multi-gigabit SerDes with equalization, milliohm PDN, dense BGA escape routing |
| **Medical / aerospace** | DFR and traceability dominate: derating, conformal coat, redundancy, documented test coverage |

Every one of these is the **same physics** from this track, weighted differently:
loop area and return paths (EMC), controlled impedance and eye margin (SI), target
impedance (PI), copper and vias (thermal), and DFM/DFT/DFR for production.

## The design-to-product pipeline

```mermaid
flowchart TB
  REQ["requirements"] --> SCH["schematic capture"]
  SCH --> STK["stackup + impedance plan"]
  STK --> LAY["placement + routing"]
  LAY --> SIM["SI / PI / thermal / DRC checks"]
  SIM --> FAB["fab + assembly"]
  FAB --> BRINGUP["bring-up + test"]
  BRINGUP --> SHIP["volume production"]
  BRINGUP -->|"issues"| SCH
```

## Board bring-up: a disciplined first-power sequence

When the first prototype lands, resist the urge to plug it in. Work outward from
power, checking at every step:

```mermaid
stateDiagram-v2
  [*] --> Inspect
  Inspect --> PowerOffChecks: visual + DMM
  PowerOffChecks --> CurrentLimitedPower: no shorts rail-to-GND
  CurrentLimitedPower --> CheckRails: bench supply, low I-limit
  CheckRails --> Clocks: rails in spec
  Clocks --> Programming: oscillators alive
  Programming --> Functional: MCU/FPGA boots
  Functional --> Debug: exercise features
  Debug --> [*]: passes
  CurrentLimitedPower --> Debug: over-current -> find short
  CheckRails --> Debug: wrong voltage -> trace it
```

Step by step:

1. **Inspect** - look for solder bridges, tombstoned parts, wrong/missing
   components, reversed polarity.
2. **Power-off checks** - DMM continuity: confirm no rail is shorted to ground,
   confirm part orientations.
3. **Current-limited first power** - feed the board from a **bench supply with a
   low current limit**. If it slams into the limit, you have a short - power down
   and find it before anything cooks.
4. **Check the rails** - measure every supply voltage at the point of load; verify
   sequencing and ripple on a scope.
5. **Clocks** - scope every oscillator/crystal; nothing digital works without them.
6. **Program and boot** - load firmware over SWD/JTAG; get the simplest "blink an
   LED" alive.
7. **Functional test** - exercise each interface, compare against your simulation
   and expectations, and reconcile every difference.

```matlab
% Bring-up sanity: expected vs measured rail, flag if out of tolerance
Vexp = 3.3; Vmeas = 3.21; tol = 0.05;     % 5% tolerance
ok = abs(Vmeas - Vexp) <= tol*Vexp;       % true -> rail in spec
```

```python
Vexp, Vmeas, tol = 3.3, 3.21, 0.05
ok = abs(Vmeas - Vexp) <= tol*Vexp        # True -> rail in spec
```

## The throughline

A schematic of nets becomes footprints on a stackup, routed as controlled-impedance
copper with continuous return paths, decoupled to a milliohm PDN, kept cool by
copper and vias, made quiet enough to pass CISPR/FCC, and designed so the factory
can build it, the line can test it, and the field can trust it. Model it
(MATLAB/Python/SPICE/field solvers), respect the physics, measure it on bring-up,
and iterate. The tools change; the loop area, the impedance, and the return path
never stop mattering.

**Next:** the final check.
