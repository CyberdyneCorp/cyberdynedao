# Intensity modulation & direct detection (IM-DD)

The simplest, cheapest and still most common scheme is **IM-DD**: modulate the
**intensity** (on/off, more or less light) and at the receiver simply detect
**power** with a photodiode. The photodiode is a *square-law* device — its current
follows optical power, discarding the optical phase entirely.

Two ways to modulate:
- **Directly modulated laser (DML)** — swing the drive current. Simple, but the
  current also shifts the wavelength (**chirp**), worsening chromatic dispersion.
- **External modulator** (e.g. Mach–Zehnder) — keep the laser steady (CW) and gate
  its output. Low chirp, used at the highest IM-DD rates.

The plain on/off format is **NRZ-OOK** (non-return-to-zero on-off keying): a 1 is
light, a 0 is dark. Because detection throws away phase, IM-DD is limited to
intensity-only formats (OOK, and multi-level **PAM4**):

```mermaid
flowchart LR
  CW["CW laser"] --> MOD["intensity modulator"]
  BITS["bit stream"] --> MOD
  MOD -->|optical power = data| FIBER["fiber"]
  FIBER --> PD["photodiode (square-law)\nI ∝ optical power"]
  PD --> RX["decision → bits"]
```

IM-DD dominates short reach and datacenters (cheap, low power). When dispersion or
reach pushes back, **PAM4** packs 2 bits/symbol to halve the symbol rate — and
beyond that, coherent detection (Advanced) recovers amplitude *and* phase.

**Next:** how noise decides whether a bit is read correctly.
