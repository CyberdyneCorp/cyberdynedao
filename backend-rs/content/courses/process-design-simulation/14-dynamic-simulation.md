# Dynamic simulation

Steady-state answers "where does the plant settle?" **Dynamic simulation**
answers "**how does it get there, and what happens when something
changes?**" It solves the same balances but keeps the **accumulation
terms** - so results are functions of time, not single numbers. Where a
steady-state model has algebraic balances, a dynamic model integrates
**differential equations** with equipment holdups, volumes and inertia.

The general dynamic balance for any quantity is:

```text
Accumulation = In - Out + Generation - Consumption

For a well-mixed tank, total mass:
   d(rho * V) / dt = m_in - m_out
For a component A with reaction:
   d(V * C_A) / dt = F_in*C_A,in - F_out*C_A - k*C_A*V
Steady state is just the special case where every d/dt = 0.
Dynamics keep the d/dt terms, so holdup and time constants matter.
```

What dynamic simulation is used for - things a steady-state model
fundamentally cannot show:

- **Startup, shutdown and transitions** - filling columns, warming
  reactors, moving between grades.
- **Control system design and tuning** - test PID loops, setpoint changes
  and disturbances *in the model* before the real plant. Aspen HYSYS
  Dynamics and Aspen Plus Dynamics are built for this.
- **Safety studies** - relief valve sizing, response to a cooling failure
  or a runaway reaction, compressor surge.
- **Operator training simulators (OTS)** - a live model behind a real
  control interface so operators practise upsets safely.

A control loop responding to a disturbance over time - the essence of what
a dynamic model reveals:

```mermaid
graph LR
    DIST["Disturbance feed change"] --> PLANT["Process with holdup"]
    PLANT --> MEAS["Measured variable drifts"]
    MEAS --> CTRL["Controller acts over time"]
    CTRL --> VALVE["Valve moves"]
    VALVE --> PLANT
    MEAS --> SETTLE["Settles to new steady state"]
```

The key mental shift: steady state ignores **time and holdup**; dynamics
put them back. A vessel's volume, a controller's tuning, and a heater's
thermal inertia all determine *how fast and how smoothly* the plant reaches
the steady state the other model predicted.

Remember: dynamic simulation keeps the accumulation terms, so it shows
startups, disturbances, control behaviour and safety transients over time -
the trajectory, not just the destination.
