# LiDAR principles and ranging

A LiDAR sensor fires a short pulse of laser light, then measures how long
the reflection takes to return. Because light travels at a known speed,
that round-trip time gives the **range** to whatever the pulse hit. This
is **time-of-flight (ToF)** ranging.

The core equation - light goes out and comes back, so divide by two:

```text
R = (c * t) / 2

R = range to the target (metres)
c = speed of light ~= 299,792,458 m/s
t = round-trip time of the pulse (seconds)

Example: a return arrives 1.0 microsecond after the pulse leaves.
R = (299,792,458 * 1.0e-6) / 2 = 149.9 m
```

Two ranging methods exist:

- **Pulsed (direct time-of-flight)** - time a discrete pulse. Standard for
  long-range airborne and terrestrial mapping.
- **Phase-based (or AMCW)** - modulate a continuous beam and measure the
  phase shift of the return. Very precise at short range, used in many
  terrestrial scanners.

A single outgoing pulse can produce **multiple returns**. Part of the beam
reflects off a treetop (**first return**), part off a branch, and part
reaches the ground (**last return**). Recording each return - or the full
**waveform** - is what lets LiDAR see *through* vegetation to the surface
below. Each return also carries an **intensity** value: how strong the
reflection was, a rough proxy for surface reflectivity.

```mermaid
graph LR
    LASER["Laser fires pulse"] --> OUT["Pulse travels out"]
    OUT --> HIT["Hits surfaces"]
    HIT --> R1["First return canopy"]
    HIT --> R2["Intermediate return branch"]
    HIT --> R3["Last return ground"]
    R1 --> TIME["Detector times each return"]
    R2 --> TIME
    R3 --> TIME
    TIME --> RANGE["Range from time of flight"]
```

Remember: LiDAR turns *time* into *distance*. Multiple returns per pulse
and per-return intensity are what make it far richer than a single
distance reading.
