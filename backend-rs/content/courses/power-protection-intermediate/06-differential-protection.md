# Differential protection

**Differential protection** is the gold standard for protecting a discrete piece
of equipment — a transformer, a busbar, a generator. The idea is **Kirchhoff's
current law**: in a healthy zone, *what flows in must flow out*, so the sum of the
currents at the boundary is (ideally) zero.

We measure current with a CT at **every** terminal of the zone and compute the
**differential current** $I_d = |\,I_\text{in} - I_\text{out}\,|$:

- **No internal fault** → $I_d \approx 0$ (the relay restrains).
- **Internal fault** → current pours in and does not come out → $I_d$ is large →
  trip **instantly**.

```mermaid
flowchart LR
  CT1["CT in"] --> Z["protected zone<br/>(transformer / bus)"]
  Z --> CT2["CT out"]
  CT1 --> D{"I_d = |I_in − I_out|"}
  CT2 --> D
  D -- "I_d ≈ 0" --> REST["restrain (healthy)"]
  D -- "I_d large" --> TRIP["trip (internal fault)"]
```

Because it compares *inside* the zone, differential protection is inherently
**selective** — it cannot see external faults — so it needs **no time grading**
and trips fast. The complications:

- **CT mismatch and saturation** create a spurious $I_d$ on heavy *through*
  faults. The cure is a **percentage (biased) differential** characteristic: the
  trip threshold rises with the through current, so only a *proportionally* large
  $I_d$ trips.
- **Transformers** add **magnetising inrush** (a large one-sided current at
  energisation) and a turns-ratio/phase shift; relays restrain on inrush using
  **2nd-harmonic** content and correct the ratio/phase in software.
- **Busbar** differential sums many feeders and must ride through external faults
  where one CT may saturate.

**Next:** the per-unit system that makes the short-circuit sums tractable.
