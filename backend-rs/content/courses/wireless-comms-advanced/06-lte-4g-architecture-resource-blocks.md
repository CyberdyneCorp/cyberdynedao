# LTE/4G architecture & resource blocks

**LTE** is an all-IP, OFDMA network. Its architecture splits cleanly into radio
and core:

- **E-UTRAN** (radio) — the **eNodeB** base stations, which handle radio,
  scheduling and handover and talk to each other directly over the **X2**
  interface.
- **EPC** (Evolved Packet Core) — the **MME** (mobility/signalling), **S-GW** and
  **P-GW** (user-data routing to the internet), and **HSS** (subscriber database).

```mermaid
flowchart LR
  UE["UE (phone)"] -->|radio| ENB["eNodeB"]
  ENB -->|S1-MME| MME["MME (signalling/mobility)"]
  ENB -->|S1-U| SGW["Serving Gateway"]
  SGW --> PGW["PDN Gateway"]
  PGW --> NET["internet / IP networks"]
  MME --> HSS["HSS (subscriber DB)"]
  ENB -.->|X2| ENB2["neighbour eNodeB"]
```

On the air, LTE schedules the **OFDMA** grid in **resource blocks (RBs)**: a RB is
**12 subcarriers** (15 kHz each → 180 kHz) over a **0.5 ms** slot. The scheduler
hands each user a set of RBs every millisecond based on their channel quality
(reported as CQI) — fast, fine-grained, opportunistic sharing in both frequency
and time. Wider channels simply have more RBs (a 20 MHz channel ≈ 100 RBs).

This RB grid plus per-user adaptive modulation and MIMO is what delivers LTE's
flexible, high throughput. 5G keeps the structure but makes it configurable.

**Next:** how 5G NR generalises all of this.
