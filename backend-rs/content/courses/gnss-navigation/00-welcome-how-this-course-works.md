# GNSS and Navigation

A **GNSS** receiver in your phone, drone or survey rover can tell you
where it is anywhere on the planet, to within a few metres - and with the
right techniques, to within a few centimetres. It does this with nothing
but faint radio signals from satellites 20000 km overhead and some careful
arithmetic. This course explains, step by step, how that works and how
engineers make it precise.

The approach is **concrete**: every lesson explains one idea directly,
shows it with a real formula, coordinate example or short Python snippet,
and draws the idea as a diagram. After each lesson there is a short quiz;
at the end, a final quiz covers the whole course.

What you will build understanding for, in order:

1. **GNSS constellations and signals** - GPS, Galileo, GLONASS, BeiDou
2. **Trilateration and pseudoranges** - turning travel time into distance
3. **Position solution and DOP** - solving for position and why geometry matters
4. **Error sources** - ionosphere, troposphere, multipath and more
5. **Differential GNSS and RTK** - reference stations and carrier phase
6. **Precise Point Positioning (PPP)** - global centimetre accuracy without a base
7. **Inertial navigation (INS)** - dead reckoning with accelerometers and gyros
8. **GNSS/INS sensor fusion** - the Kalman filter that combines them

This is the whole chain from raw satellite signal to a fused,
high-rate, robust position. Later lessons build on earlier ones, so work
through them in order.
