# High-speed serial links & SerDes

Modern interfaces abandoned wide parallel buses (skew between many bits became
unmanageable) for **high-speed serial links**: a few **differential lanes** each
running at multi-Gbps, with the clock **embedded** in the data. The block that
does this is the **SerDes** (Serializer/Deserializer) — the heart of PCIe, USB,
Ethernet, SATA, HDMI, and chip-to-chip links.

The serial link pipeline:

```
parallel data → [serialize] → [TX equalizer] → channel (lossy!) → [RX equalizer]
              → [CDR: clock-data recovery] → [deserialize] → parallel data
```

The defining challenge: at 10–100+ Gbps, the channel (the very traces, vias, and
connectors of this track) has **severe loss** — often **20–40 dB** at the Nyquist
frequency — so the eye at the receiver is **completely closed** before any
processing. The link works only because of aggressive **equalization** (next
lessons) that undoes the channel's filtering.

Key SerDes concepts:

- **Embedded clock & CDR** — there's no separate clock line; the receiver's
  **Clock-Data Recovery** extracts timing from the data edges, so the data must be
  **DC-balanced** with enough transitions (via **line coding**: 8b/10b, 64b/66b, or
  **scrambling**) — long runs of identical bits would starve the CDR.
- **Lanes & bonding** — bandwidth scales by adding lanes (PCIe ×1, ×4, ×16).
- **Modulation** — beyond 2-level **NRZ**, modern links use **PAM4** (4 levels, 2
  bits/symbol) to double data rate within the same bandwidth — at the cost of
  smaller eyes and tighter noise margins (three eyes, ⅓ the spacing).

The mindset shift for advanced SI: you no longer aim for a "clean" signal at the
pins — the channel **will** close the eye. Instead you **co-design the channel and
the equalization** so that, after the receiver's processing, the **recovered** eye
meets the BER target. SI sign-off becomes **statistical link analysis** (millions
of bits, BER bathtub curves) rather than looking at a single waveform. Equalization
is what makes it possible — starting next.
