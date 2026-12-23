# Multiple access: FDMA, TDMA, CDMA, OFDMA

How do many users share one channel without clobbering each other? Each
generation answered differently by dividing a different **resource**:

- **FDMA** (frequency) — give each user their own **frequency** slice. Simple
  (1G), but slices sit idle when a user is quiet.
- **TDMA** (time) — everyone shares a frequency but takes turns in **time slots**
  (2G GSM). Bursty, needs tight timing.
- **CDMA** (code) — everyone transmits at once on the same frequency, separated by
  orthogonal **spreading codes** (2G IS-95, 3G). Robust, soft capacity limit.
- **OFDMA** (frequency + time) — split the band into many narrow **subcarriers**
  and assign each user a block of subcarriers *and* time (4G/5G). Flexible and
  spectrally efficient — the modern winner.

```mermaid
flowchart TB
  R["one shared channel"] --> F["FDMA: split by FREQUENCY"]
  R --> T["TDMA: split by TIME slot"]
  R --> C["CDMA: split by CODE (all share freq+time)"]
  R --> O["OFDMA: split by subcarrier blocks (freq + time)"]
```

The trend is from rigid single-axis division (FDMA) toward **two-dimensional,
schedulable** resources (OFDMA), which lets the network hand each user exactly
the slice they need, when they need it.

**Next:** test what you've learned.
