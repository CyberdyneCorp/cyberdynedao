# Trilateration and pseudoranges

The core idea of GNSS is **trilateration**: if you know your distance to
several satellites whose positions you know, you can solve for your own
position. One distance puts you on a sphere around a satellite; two
spheres intersect in a circle; three narrow it to two points; a fourth
resolves the ambiguity.

How does the receiver measure distance? It measures **travel time**. Each
satellite stamps its signal with the transmit time; the receiver notes the
arrival time; the difference times the speed of light is the range:

```text
range = c * (t_arrival - t_transmit)
```

There is a catch. The satellites carry atomic clocks, but your receiver
has a cheap quartz clock that is **offset** from GNSS time by some unknown
bias. That bias multiplied by the speed of light is a large error in every
range - so the measured range is not the true geometric range. We call it
a **pseudorange**:

```text
P_i = rho_i + c * dt_receiver + errors

  P_i          measured pseudorange to satellite i
  rho_i        true geometric distance to satellite i
  c * dt_recv  receiver clock bias (SAME unknown for all satellites)
  errors       atmosphere, orbit, noise (later lessons)
```

The key insight: the **receiver clock bias is the same unknown in every
pseudorange**. So there are four unknowns - your x, y, z and that clock
bias dt. Four unknowns need **four equations**, which is why you need at
least **four satellites** for a 3D fix (not three, as pure geometry would
suggest).

```mermaid
graph TD
    S1["Satellite 1 range"] --> SOLVE["Solve four unknowns"]
    S2["Satellite 2 range"] --> SOLVE
    S3["Satellite 3 range"] --> SOLVE
    S4["Satellite 4 range"] --> SOLVE
    SOLVE --> XYZ["Receiver position x y z"]
    SOLVE --> DT["Receiver clock bias"]
```

The geometric range itself is just the distance between two points in
Earth-centred Earth-fixed (ECEF) coordinates:

```python
import math

def geometric_range(sat_xyz, rx_xyz):
    # both in ECEF metres
    return math.dist(sat_xyz, rx_xyz)

sat = (15600000.0, 7540000.0, 20140000.0)   # a satellite in ECEF
rx  = (1113000.0, -4850000.0, 3990000.0)     # a receiver on the ground
print(round(geometric_range(sat, rx)))       # -> distance in metres
```

Remember: a GNSS receiver does not measure distance directly - it measures
time, corrupted by its own clock, giving a pseudorange. Solving four of
them together recovers both position and the clock bias.
