# Connectors, splices & practical losses

Theory assumes a continuous fiber; real links are stitched from segments joined by
**connectors** (mateable) and **splices** (permanent). Every joint costs power and
can reflect light back.

**Loss mechanisms at a joint**
- **Lateral / angular misalignment** of the two cores — the biggest culprit in
  single-mode fiber with its $9\,\mu$m core.
- **End-gap and end-face quality** — air gaps, dirt, scratches.
- **Mode-field / core-diameter mismatch** between dissimilar fibers.

Typical numbers to budget:

| Joint type | Insertion loss | Notes |
|---|---|---|
| Fusion splice | $\sim 0.02$–$0.1$ dB | melted together; lowest loss |
| Mechanical splice | $\sim 0.1$–$0.3$ dB | quick field repair |
| Connector (mated pair) | $\sim 0.2$–$0.5$ dB | reusable, plus back-reflection |

**Return loss / reflectance** also matters: reflections destabilise lasers and
add noise. Angled polished connectors (**APC**) bounce reflections into the
cladding, giving far better return loss than flat **PC** connectors.

The whole point of the earlier power budget is to **count every one of these
joints**. A long route with dozens of connectors can lose several dB before the
fiber attenuation is even considered.

```mermaid
flowchart LR
  TX["Tx"] -->|launch| C1["connector\n0.3 dB"]
  C1 --> F1["fiber span\nα·L"]
  F1 --> SP["fusion splice\n0.05 dB"]
  SP --> F2["fiber span\nα·L"]
  F2 --> C2["connector\n0.3 dB"]
  C2 --> RX["Rx (≥ sensitivity?)"]
```

**Next:** test what you've learned.
