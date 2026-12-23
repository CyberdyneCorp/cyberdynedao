# Directional overcurrent protection

Plain overcurrent relays only see **magnitude** — they cannot tell *which way*
the fault current flows. On a **ring main** or a line fed from **both ends**,
fault current can arrive from either direction, and a non-directional relay would
trip for faults behind it as well as in front.

A **directional relay** adds a **polarising** reference (a voltage from a VT) and
compares its **phase angle** with the current. If the current leads/lags the
reference within the *forward* window, it trips; current flowing the other way is
**blocked**.

$$\text{operate if } \cos\!\left(\theta_I - \theta_\text{pol} - \theta_\text{MTA}\right) > 0,$$

where $\theta_\text{MTA}$ is the **maximum-torque angle**, chosen to align the
relay's most-sensitive direction with the expected fault-current angle.

```mermaid
flowchart LR
  SA["source A"] --> CBA["CB + dir. relay"]
  CBA --> F(("fault"))
  F --> CBB["CB + dir. relay"]
  CBB --> SB["source B"]
  CBA -. "looks right -> trips" .-> F
  CBB -. "looks left -> trips" .-> F
```

With directionality, two relays guarding a doubly-fed line each trip only for
faults **in front of them**, isolating the line from both ends while leaving the
sources connected. Directional comparison is also the basis of the pilot schemes
in the Advanced course.

**Next:** protection that needs no coordination delay at all — differential.
