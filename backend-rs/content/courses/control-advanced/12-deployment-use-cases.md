# Deployment & use cases

The math is half the job; making a loop survive contact with hardware is the
other half.

## The practical checklist

- **Sample fast enough.** Discretize at 10-20x your closed-loop bandwidth; too
  slow adds delay that erodes phase margin.
- **Respect actuators.** Saturation and slew limits are always there - add
  anti-windup (PID) or constraints (MPC), and never assume infinite authority.
- **Filter measurements.** Sensor noise rides straight through derivative and
  observer gains. Filter, but watch the added phase lag.
- **Mind delay.** Computation, comms, and transport delay all eat phase margin -
  the gap between a sim that works and hardware that oscillates.
- **Schedule gains** when the plant changes with operating point (airspeed,
  load): a set of controllers blended by a measured variable.
- **Always have a fallback.** Bumpless manual override, constraint-relaxation,
  and watchdog timers turn a controller into a *system*.

## Where it all shows up

| Domain | Typical choice |
|--------|----------------|
| Drones / robotics | cascaded PID, LQR, increasingly ADRC |
| Process industry (refining, chemicals) | MPC over hundreds of loops |
| Automotive (cruise, traction, EV motors) | PID + gain scheduling, ADRC for drives |
| Aerospace (autopilot, attitude) | LQR/LQG, robust control |
| Power electronics / motor drives | PI + ADRC, fast inner loops |
| Temperature / HVAC | PID, sometimes MPC for efficiency |

## The throughline

Whatever the controller - PID, LQR, MPC, ADRC - the loop is the same idea Watt
built in 1788: **measure, compare, correct.** Choose the simplest controller
that meets the spec, model only what the dominant dynamics demand, and respect
noise, delay, and saturation. The tool changes; the discipline doesn't. And
whether you prototype in MATLAB or Python, the workflow is identical - only the
syntax differs.

**Next:** the final check.
