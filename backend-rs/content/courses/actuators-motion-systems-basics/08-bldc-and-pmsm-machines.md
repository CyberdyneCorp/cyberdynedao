
# BLDC and PMSM machines

**Brushless** machines move the windings to the stator and put permanent magnets
on the rotor, then commutate *electronically* with a power inverter instead of
brushes. This removes the wearing brushes, improves efficiency and power density,
and is why nearly all modern servos, drones and EVs use brushless motors.

Two flavours differ by how they are driven:

- **BLDC** (trapezoidal): six-step commutation, often using Hall sensors. Simple
  and cheap, but torque ripples at the commutation transitions.
- **PMSM** (sinusoidal): the windings carry sinusoidal currents controlled with
  **field-oriented control (FOC)**, giving smooth, ripple-free torque — the
  servo-grade choice.

```mermaid
flowchart LR
    POS[Rotor position<br/>Hall / encoder] --> COMM[Commutation logic]
    COMM --> INV[3-phase inverter]
    DC[DC bus] --> INV
    INV --> M[Brushless motor]
    M --> POS
```

Torque is produced when stator current leads the rotor magnets correctly;
keeping that phase relationship is the whole job of commutation. With sinusoidal
drive the three phase currents are 120° apart:

```plot
{"title": "Three-phase sinusoidal stator currents", "xLabel": "electrical angle (rad)", "yLabel": "current (A)", "xRange": [0,7], "yRange": [-1.4,1.4], "grid": true, "functions": [{"expr": "sin(x)", "label": "phase A", "color": "#2563eb"}, {"expr": "sin(x-2.094)", "label": "phase B", "color": "#dc2626"}, {"expr": "sin(x+2.094)", "label": "phase C", "color": "#16a34a"}]}
```

The result is a motor with a flat, brush-free torque-speed characteristic and
the highest efficiency of the common electric actuators.

**Next:** gears and screws — turning rotation into useful motion.
