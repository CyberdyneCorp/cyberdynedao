# Cascade, ratio and feedforward control

A single feedback loop is often not enough. Three classic multi-loop
structures handle disturbances a lone PID handles poorly.

## Cascade control

Put one loop **inside** another. The **outer (primary/master)** controller
sets the **setpoint** of an **inner (secondary/slave)** controller, which
acts on the valve. The inner loop must be **faster** than the outer.

Example: a reactor temperature (slow, primary) sets the setpoint for a
jacket-flow or jacket-temperature loop (fast, secondary). If cooling-water
pressure dips, the fast inner loop corrects the jacket flow *before* the
reactor temperature even notices - the disturbance is caught early.

```text
Rule of thumb: the inner (secondary) loop should be roughly
3 to 5 times faster than the outer (primary) loop, or cascade
gives little benefit.
```

## Ratio control

Hold two flows in a fixed **ratio** - essential for blending and combustion.
The controller sets one flow (the *manipulated* stream) as a multiple of a
measured *wild* stream:

```text
SP_B  =  R * F_A

F_A = measured wild flow (e.g. air)
R   = desired ratio (e.g. fuel-to-air)
SP_B = setpoint for the controlled flow (e.g. fuel)
```

## Feedforward control

**Measure the disturbance and act before it reaches the PV.** Feedback is
always a step behind because it waits for an error; feedforward uses a
model of the disturbance's effect to cancel it in advance. It is powerful
but imperfect (models are never exact), so it is almost always paired
**with** feedback, which mops up the residual error.

```mermaid
graph LR
    FA["Wild flow F A measured"] --> RATIO["Multiply by ratio R"]
    RATIO --> SPB["Setpoint for controlled flow"]
    DIST["Measured disturbance"] --> FF["Feedforward model"]
    FF --> SUM["Combine with feedback"]
    OUTER["Primary controller"] --> INNER["Secondary setpoint cascade"]
    INNER --> SUM
    SUM --> VALVE["Control valve"]
```

Remember: cascade nests a fast inner loop to catch disturbances early;
ratio ties one flow to another; feedforward acts on a measured disturbance
before it hits - and all three are usually combined with plain feedback.
