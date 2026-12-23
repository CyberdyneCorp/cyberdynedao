# Wavelength-division multiplexing (WDM/DWDM)

A single fiber can carry many independent channels at once if each uses a
**different wavelength** — like many radio stations on one cable. **WDM**
multiplexes several lasers into one fiber and de-multiplexes them at the far end.

- **CWDM** (coarse) — wide $20\,$nm spacing, no temperature control, cheap; a
  handful of channels for metro/access.
- **DWDM** (dense) — tight spacing on the **ITU grid** ($100\,$GHz $\approx 0.8\,$nm,
  or $50/25\,$GHz), packing **dozens to 100+ channels** into the C-band. The
  workhorse of long-haul, multiplying one fiber's capacity into the tens of Tb/s.

Channels occupy the low-loss C-band so a single **EDFA** (next lesson) can amplify
them all together. **ROADMs** (reconfigurable optical add-drop multiplexers) then
route individual wavelengths through a mesh network without converting back to
electronics.

```mermaid
flowchart LR
  L1["λ₁ Tx"] --> MUX["WDM mux"]
  L2["λ₂ Tx"] --> MUX
  L3["λ₃ Tx"] --> MUX
  MUX -->|all λ on one fiber| AMP["EDFA"]
  AMP --> DEMUX["WDM demux"]
  DEMUX --> R1["λ₁ Rx"]
  DEMUX --> R2["λ₂ Rx"]
  DEMUX --> R3["λ₃ Rx"]
```

The channels must stay on their assigned grid slots; laser drift, crosstalk and
nonlinear mixing (later in this course) set how tightly they can be packed.

**Next:** amplifying all those channels at once.
