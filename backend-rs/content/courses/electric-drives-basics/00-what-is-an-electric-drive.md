# What is an electric drive?

An **electric drive** is the complete system that converts electrical energy
into controlled mechanical motion. It is far more than a bare motor: it is the
chain that takes a *command* (a desired speed or torque) and a *power source*
and delivers a precisely controlled shaft output to a mechanical load.

A modern drive has four functional blocks:

- **Power converter** — power electronics (rectifier + inverter) that shape
  voltage and current fed to the motor.
- **Motor** — the electromechanical energy converter (DC, induction, PMSM…).
- **Sensors / feedback** — current, position and speed measurement.
- **Controller** — the brain that compares command to feedback and drives the
  converter so the error goes to zero.

```mermaid
flowchart LR
    CMD[Speed / torque command] --> CTRL[Controller]
    CTRL --> CONV[Power converter<br/>rectifier + inverter]
    SRC[AC / DC supply] --> CONV
    CONV --> M[Motor]
    M --> LOAD[Mechanical load]
    M -- current / speed / position --> FB[Sensors]
    FB --> CTRL
```

The defining feature is the **feedback loop**: the controller continuously
measures what the motor is doing and corrects the converter output. That is what
separates a *drive* from simply switching a motor on.

Drives move roughly half of all generated electricity through pumps, fans,
conveyors, EV traction and robotics — so efficient, controllable drives are a
huge lever on energy use.

**Next:** the motor types that sit inside a drive.
