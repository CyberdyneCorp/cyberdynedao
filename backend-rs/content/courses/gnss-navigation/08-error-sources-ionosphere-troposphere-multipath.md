# Error sources (ionosphere, troposphere, multipath)

A raw single-frequency fix is good to only a few metres because the
pseudorange is corrupted by several **error sources**. Understanding them
is the key to every precise technique that follows - each technique is
really just a way to remove one or more of these errors.

The main contributors, with rough magnitudes:

- **Ionospheric delay** (up to ~5 m, largest) - free electrons in the
  upper atmosphere slow the code. Crucially it is **dispersive**: it
  depends on frequency, so a **dual-frequency** receiver (L1 and L5) can
  measure and cancel most of it.
- **Tropospheric delay** (~0.5 to 3 m) - the lower, wet atmosphere delays
  the signal. It is **not** frequency-dependent, so dual frequency does
  not help; it is handled with models and by estimating it.
- **Multipath** (up to a few metres) - the signal bounces off buildings,
  water or the ground and arrives via a longer path. Highly local, hard to
  model, worst in cities. Good antennas and choke rings suppress it.
- **Satellite clock and orbit (ephemeris) errors** (~1 m) - the broadcast
  clock and orbit are slightly off; precise products correct them.
- **Receiver noise** (a few decimetres) - thermal noise in the receiver.

The pseudorange error budget adds up like this (errors are largely
independent, so combine as a root-sum-of-squares):

```text
sigma_UERE = sqrt( sigma_iono^2 + sigma_tropo^2 + sigma_mp^2
                   + sigma_clk^2 + sigma_orb^2 + sigma_noise^2 )

position_error ~= DOP * sigma_UERE     (UERE = User Equivalent Range Error)
```

The dual-frequency ionosphere cancellation is worth seeing - because the
delay scales as 1 over frequency squared, combining two frequencies
removes the first-order term:

```text
P_ionofree = (f1^2 * P_L1 - f5^2 * P_L5) / (f1^2 - f5^2)
```

```mermaid
graph TD
    SAT["Satellite signal"] --> IONO["Ionosphere delay dispersive"]
    IONO --> TROPO["Troposphere delay wet"]
    TROPO --> MP["Multipath reflections"]
    MP --> RX["Receiver noise"]
    RX --> PR["Corrupted pseudorange"]
    IONO --> DF["Dual frequency cancels iono"]
    MP --> ANT["Good antenna suppresses multipath"]
```

Remember: iono (cancel with dual frequency), tropo (model it), multipath
(better antenna and siting), plus clock and orbit errors - the total
User Equivalent Range Error, multiplied by DOP, is your position error.
