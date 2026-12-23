# Feedback control and the control loop

**Feedback control** is the central idea: measure the controlled variable,
compare it to the **setpoint (SP)**, and adjust an input to drive the
difference toward zero. That difference is the **error**:

```text
error  e(t)  =  SP  -  PV        (setpoint minus process variable)
```

The pieces of every single loop:

- **Process variable (PV)** - what you are controlling (a tank temperature).
- **Setpoint (SP)** - the target value.
- **Controller** - computes an output from the error.
- **Final control element** - usually a **control valve** that moves the
  **manipulated variable (MV)** (say, steam flow).
- **Disturbance** - anything else that pushes the PV around (feed temp).

The signal travels around a **closed loop**: sensor to controller to valve
to process and back to sensor. Because the controller output eventually
affects its own input, the loop can either settle nicely or, if pushed too
hard, **oscillate** or go unstable.

Two big choices define the loop's character:

- **Direct vs reverse acting** - which way the controller moves its output
  as PV rises. Get this wrong and feedback becomes *positive* feedback,
  driving the loop away from setpoint. It must match the process and valve
  action (e.g. air-to-open vs air-to-close, fail-safe).
- **Feedback vs feedforward** - feedback reacts to error *after* it appears
  (robust, but always a step behind); feedforward acts on a measured
  disturbance *before* it reaches the PV (fast, but needs a model). More on
  feedforward in a later lesson.

```mermaid
graph LR
    SP["Setpoint SP"] --> CMP["Compare error equals SP minus PV"]
    PV["Measured PV"] --> CMP
    CMP --> CTRL["Controller"]
    CTRL --> VAL["Control valve MV"]
    VAL --> PROC["Process"]
    DIST["Disturbance"] --> PROC
    PROC --> SENSE["Sensor"]
    SENSE --> PV
```

Remember: feedback closes the loop - measure, subtract from setpoint, act -
and the direction of controller action must be set so that acting *reduces*
the error, not amplifies it.
