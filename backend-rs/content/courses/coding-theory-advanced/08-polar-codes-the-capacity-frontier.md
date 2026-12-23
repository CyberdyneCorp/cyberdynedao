# Polar codes & the capacity frontier

**Polar codes** (Arıkan, 2009) are the first codes **proven** to *achieve* channel
capacity with low-complexity encoding and decoding — a landmark that won them a
place in the 5G standard barely a decade after their invention.

The idea is **channel polarisation**. Combine $N$ copies of a channel through a
recursive transform; as $N$ grows, the synthesised sub-channels split into two
extremes: some become **almost perfect** (capacity → 1) and the rest become
**almost useless** (capacity → 0). The encoder then puts **data on the good
sub-channels** and fixes the bad ones to known "frozen" bits.

```mermaid
flowchart LR
  U["N input slots"] --> POL["polarising transform<br/>(recursive XOR butterfly)"]
  POL --> SPLIT{"sub-channels polarise"}
  SPLIT -->|"good (≈ noiseless)"| DATA["carry data bits"]
  SPLIT -->|"bad (≈ useless)"| FROZEN["frozen bits (known 0)"]
  DATA --> SC["successive-cancellation decoder"]
  FROZEN --> SC
  SC --> OUT["decoded message"]
```

The fraction of *good* sub-channels converges to exactly the channel capacity $C$ —
so a long polar code transmits at any rate below $C$ reliably. Decoding by
**successive cancellation** (especially the list variant, SCL, with a CRC aid) is
practical and, at the short block lengths of control signalling, competitive with
LDPC. 5G uses polar codes for control channels and LDPC for data — different tools
for different jobs.

**Next:** how all of this is used in practice.
