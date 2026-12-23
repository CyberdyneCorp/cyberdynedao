# What is control? A short history

**Control engineering** is the art of making a system *behave the way you want*
by measuring what it does and adjusting what you feed it. A thermostat holds a
room at 21 degrees; cruise control holds your speed up a hill; an autopilot
holds a heading in gusty wind. In every case: **measure, compare to a goal,
correct, repeat.**

```mermaid
flowchart LR
  R[setpoint r] --> S(("sum"))
  S -- "error e" --> C[Controller]
  C -- "u" --> P[Plant / process]
  P -- "output y" --> SENS[Sensor]
  SENS -- "-" --> S
```

## A field with deep roots

- **1788 - Watt's flyball governor.** James Watt's spinning-ball governor held a
  steam engine's speed steady. Faster spin flings the balls out, which closes
  the steam valve. The first widely-used automatic feedback controller.
- **1868 - Maxwell, "On Governors".** James Clerk Maxwell wrote the equations
  explaining *why* some governors hunted (oscillated) - the birth of control
  **theory** and stability analysis.
- **1922 - Minorsky and the PID idea.** Nicolas Minorsky, analysing automatic
  ship steering for the US Navy, formalised proportional-integral-derivative
  action by watching how a helmsman steers.
- **1930s-40s - Bell Labs and the frequency domain.** Harry Nyquist (1932) and
  Hendrik Bode (1940s) developed the frequency-response tools (Nyquist, Bode
  plots, stability margins) that still dominate classic design.
- **1948 - Wiener's *Cybernetics* and Evans' root locus.** Feedback became a
  unifying idea across engineering and biology; Walter Evans gave designers the
  root-locus method.
- **1960 - Kalman and modern control.** Rudolf Kalman recast control in
  **state-space**, and his **Kalman filter** flew on Apollo. This split the
  field into *classic* (frequency-domain) and *modern* (state-space).
- **1970s-80s - MPC in industry.** Oil refineries deployed **Model Predictive
  Control** to push processes against constraints profitably.
- **1990s-2000s - ADRC.** Jingqing Han proposed **Active Disturbance Rejection
  Control**, estimating and cancelling disturbances in real time - now common in
  motion control and power electronics.

> **Practical takeaway:** the *ideas* are old and the *math* is mature. Most of
> the job is modeling honestly, choosing the simplest controller that meets the
> spec, and respecting real-world limits (noise, delay, saturation). This track
> builds from PID up to MPC and ADRC with that mindset.

**Next:** the central idea - open vs. closed loop, and why feedback works.
