# Protection systems: relays, breakers & coordination

When a fault happens, the grid must disconnect the faulted part **fast** (tens of
milliseconds) and disturb as little else as possible. That job belongs to
**protection**: relays that sense trouble and **circuit breakers** that interrupt
the current.

## The players

- **Instrument transformers** (CTs and VTs) shrink huge currents/voltages down to
  safe levels a relay can measure.
- **Protective relay** - the brain. Decides if what it sees is a fault and issues
  a trip. Modern ones are digital microprocessors running protection algorithms.
- **Circuit breaker** - the muscle. Mechanically opens to interrupt fault current
  (using oil, SF6 gas, vacuum, or air to quench the arc).

## Common relay types

| Relay | Senses | Used for |
|-------|--------|----------|
| Overcurrent (50/51) | current above a threshold | feeders, backup |
| Distance (21) | impedance (V/I) to the fault | transmission lines |
| Differential (87) | current in vs out mismatch | transformers, busbars |
| Directional | fault direction | meshed networks |

## Inverse-time overcurrent: bigger fault, faster trip

An overcurrent relay's trip time gets **shorter** as the current gets **larger** -
an inverse-time curve. This lets a small overload ride through briefly while a
dead short trips almost instantly. Slide the time dial:

```plot
{"title": "Inverse-time overcurrent relay curve (slide the time dial)", "xLabel": "fault current (multiples of pickup)", "yLabel": "trip time (s)", "xRange": [1.2, 10], "yRange": [0, 6], "grid": true, "controls": [{"name": "TD", "range": [0.1, 1], "value": 0.5, "label": "time dial setting"}], "functions": [{"expr": "TD*13.5/(x - 1)", "label": "trip time (IEC standard inverse)"}]}
```

## Coordination and protection zones

The grid is divided into overlapping **protection zones** (around each line, bus,
transformer, generator), so every point is covered and no fault goes unseen. The
relays are **coordinated**: the device nearest the fault trips first, and the
upstream device waits a **grading margin** (~0.3 s) as backup - so a single fault
takes out the smallest possible chunk.

```mermaid
flowchart LR
  SRC["source"] --> CB1["breaker 1 (slow backup)"]
  CB1 --> CB2["breaker 2 (faster)"]
  CB2 --> CB3["breaker 3 (fastest, near load)"]
  CB3 --> LOAD["load + fault"]
```

## Real-world example

On a radial feeder, a fault at the far end should trip only the nearest
downstream **recloser**, not the substation breaker - so one customer's tree-on-a-
line does not black out the whole town. Reclosers even try re-energizing a few
times to clear temporary faults (a branch that burns away) before locking out.

```matlab
TD = 0.5; M = 5;                   % time dial, current in multiples of pickup
t_trip = TD*13.5/(M - 1);          % IEC standard-inverse trip time (s)
```

```python
TD = 0.5; M = 5                    # time dial, current in multiples of pickup
t_trip = TD*13.5/(M - 1)           # IEC standard-inverse trip time (s)
```

**Next:** keeping the voltage healthy with reactive power.
