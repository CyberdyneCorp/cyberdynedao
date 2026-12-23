# Teleprotection & pilot schemes

Zone 1 only covers ~80% of a line, so a fault in the last 20% is cleared
**instantly at one end** but only after a **Zone 2 delay at the other**. For
critical lines that is too slow. **Pilot (teleprotection) schemes** add a
**communication channel** between the two line ends so *both* breakers trip
**high-speed** for *any* in-line fault.

Two families:

- **Permissive schemes** — a relay sends a "permit to trip" signal when it sees a
  forward fault. **PUTT** (permissive underreach) keys on a Zone-1 pickup; **POTT**
  (permissive overreach) keys on a Zone-2 (overreaching) pickup. The remote end
  trips fast only if it *also* sees a forward fault **and** receives the permit.
- **Blocking schemes** — a relay sends a **block** signal when it sees a
  *reverse* (external) fault, restraining the remote end; absence of a block lets
  it trip.

```mermaid
flowchart LR
  RA["relay A (forward pickup)"] -- "permit / block signal" --> CH(("comm channel"))
  CH -- "signal" --> RB["relay B (forward pickup)"]
  RA --- LINE["protected line"]
  RB --- LINE
  RA -- "trip A fast" --> LINE
  RB -- "trip B fast" --> LINE
```

Channels range from **fibre** (today's choice — fast, immune to the fault),
**power-line carrier**, microwave, to direct copper pilot wires. **Line current
differential** is the modern extreme: each end shares its *current samples* over
fibre so the relays compute a true differential of the whole line — selective,
fast and reach-independent. Channel **delay, security and dependability** trade
off: a blocking scheme is secure if the channel fails open; a permissive scheme is
dependable if it fails closed.

**Next:** protecting the rotating and static plant.
