# Instrument transformers: CTs & VTs

A relay cannot connect directly to a line carrying kiloamps at hundreds of
kilovolts. **Instrument transformers** scale those quantities down to safe,
standard levels — typically **5 A** (or 1 A) and **110 V** — and isolate the
relay from the primary circuit.

- **Current transformer (CT)** — its primary is in series with the line; it
  outputs a current *proportional* to the line current. A 1000:5 CT turns 1000 A
  into 5 A. **Never open-circuit a CT secondary under load** — the voltage
  spikes dangerously.
- **Voltage transformer (VT/PT)** — its primary is across the line; it outputs a
  scaled voltage. A 132 kV : 110 V VT lets a relay "see" system voltage.

```mermaid
flowchart LR
  subgraph Primary["high-voltage line"]
    L1["line current (kA)"]
    L2["line voltage (kV)"]
  end
  L1 --> CT["CT 1000:5"]
  L2 --> VT["VT 132kV:110V"]
  CT --> R["protective relay<br/>(5 A, 110 V)"]
  VT --> R
  R --> CB["trip -> circuit breaker"]
```

The key non-ideal effect is **CT saturation**: at very high fault currents the
core saturates and the secondary output is no longer proportional — it collapses
and distorts. Saturation can blind or mis-operate a relay, so CTs are
deliberately sized (knee-point voltage, accuracy class such as **5P20**) for the
maximum fault current they must reproduce.

**Next:** how relays divide the system into zones and back each other up.
