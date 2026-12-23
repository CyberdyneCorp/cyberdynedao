# TCP congestion control

Flow control protects the *receiver*; **congestion control** protects the
*network* from collapse when too many senders flood shared links. TCP probes for
available bandwidth and backs off on loss (which it treats as the congestion
signal). The classic algorithm:

- **Slow start.** Begin with a tiny congestion window (**cwnd**) and **double**
  it every round-trip — exponential ramp-up — until a threshold or a loss.
- **Congestion avoidance (AIMD).** Past the threshold, grow **linearly** (+1 per
  RTT) — gentle probing.
- **On loss** (timeout / triple-duplicate-ACK): **multiplicative decrease** —
  cut cwnd (roughly in half), then resume.

This **Additive-Increase / Multiplicative-Decrease (AIMD)** rule produces the
famous **sawtooth**: climb gently, halve on loss, climb again. It's both *stable*
and *fair* — competing flows converge toward an equal share of a link.

The amount of data in flight is **min(cwnd, receive window)**, so throughput is
roughly `window / RTT`. High-latency links need big windows to stay full — which
is exactly the **bandwidth-delay product** (next lesson).

Modern variants change the climb/back-off: **CUBIC** (Linux default, better on
high-speed links) and **BBR** (Google — models bandwidth and RTT directly
instead of treating loss as the only signal). You'll simulate the AIMD sawtooth
next.
