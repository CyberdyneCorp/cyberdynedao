
# Stepper motors and open-loop indexing

A **stepper motor** moves in fixed angular increments — *steps* — by energizing
its phases in sequence. A common hybrid stepper has 200 full steps per
revolution (1.8° each). Because the rotor snaps to known positions, a stepper
can be driven **open loop**: count the pulses you send and you know where the
rotor is, with no encoder. That makes steppers cheap and simple for indexing
tasks like 3D printers and small CNC machines.

```mermaid
flowchart LR
    CMD[Step + direction pulses] --> DRV[Stepper driver]
    DRV --> PH[Phase A / Phase B currents]
    PH --> ROT[Rotor advances one step per pulse]
```

The catch is the **torque-speed tradeoff**: as step rate rises, winding
inductance limits how fast current (and thus torque) builds, so available torque
falls steeply with speed. Push too hard and the motor *loses steps* silently —
the worst failure mode, since open loop has no way to detect it.

```plot
{"title": "Stepper pull-out torque vs speed", "xLabel": "step rate (kHz)", "yLabel": "torque (N*m)", "xRange": [0,4], "yRange": [0,0.6], "grid": true, "functions": [{"expr": "0.5*exp(-0.4*x)", "label": "pull-out torque", "color": "#2563eb"}]}
```

**Microstepping** subdivides each full step (e.g. 16×) by driving the two phases
with sinusoidal currents, giving smoother motion and finer resolution — but it
does *not* proportionally increase static accuracy or torque. Steppers also
dissipate heat even when holding still, since they carry rated current at zero
speed.

**Next:** brushless DC and PMSM machines.
