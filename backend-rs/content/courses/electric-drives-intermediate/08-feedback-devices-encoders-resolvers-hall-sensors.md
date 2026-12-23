# Feedback devices: encoders, resolvers & Hall sensors

Closed-loop control needs to *measure* current, speed and position. Current is
sensed with shunts or Hall current transducers; **shaft position and speed** come
from dedicated feedback devices.

- **Incremental encoder** — an optical disk emits two square waves (A, B) in
  quadrature; counting edges gives position, the A/B phase order gives direction,
  and a Z pulse marks one reference per revolution. High resolution, low cost, but
  gives only *relative* position until it sees the index.
- **Absolute encoder** — outputs a unique digital code for every position, so the
  angle is known the instant power is applied — vital for safe servo start-up.
- **Resolver** — a rugged rotary transformer; sine and cosine windings produce
  $\sin\theta$ and $\cos\theta$, from which $\theta$ is recovered. Survives heat,
  vibration and dirt — favoured in EV traction and aerospace.
- **Hall-effect sensors** — three digital sensors give 60°-resolution rotor
  position, just enough to commutate a BLDC motor cheaply.

The choice is set by the control method. **V/f** needs little or none; a **vector
drive** needs accurate, high-resolution position (encoder or resolver) to align
its reference frame with the rotor. Resolution and latency of the sensor directly
cap the achievable loop bandwidth and smoothness.

**Next:** recovering energy when the motor brakes.
