# Applications & the throughline: from transmission line to mmWave system

Every concept in this track converges in real systems. This capstone walks
through a few and ties the ideas together.

## Case study 1: a 5G mmWave base station

```mermaid
flowchart LR
  BB["baseband / MIMO processor"] --> TRX["transceivers"]
  TRX --> PA["per-element power amps"]
  PA --> PH["phase shifters"]
  PH --> ARR["patch phased array"]
  ARR --> BEAM["steered beams per user"]
```

It uses **microstrip transmission lines** and **matching** to feed a **patch
array**; **phased-array beamforming** steers narrow beams to recover the harsh
**mmWave path loss**; **massive MIMO** sends parallel streams; **LNAs** set the
uplink noise floor; **circulators/duplexers** share the array between transmit and
receive. Everything you learned, in one box.

## Case study 2: automotive radar (77 GHz FMCW)

A chirp generator drives a transmit antenna; echoes mix down to a **beat
frequency** that an FFT turns into **range and velocity**. A small **patch array**
beamforms to scan azimuth. **Link budget** and **noise figure** set detection
range; **antenna sidelobes** must be low to reject road clutter.

## Case study 3: a satellite link

A ground **parabolic dish** (high aperture gain) and a low-noise **LNB** at the
feed; the **Friis equation** with huge path loss but high antenna gains closes the
link; **waveguide** runs handle high power with low loss; **polarization** reuse
doubles capacity. Deep-space links (Voyager) push this to the extreme.

## The fields where this matters

| Field | What microwave engineering provides |
|-------|-------------------------------------|
| **Wireless (5G/6G, Wi-Fi)** | the entire RF front-end and antenna array |
| **Radar** | automotive, weather, defense, altimetry |
| **Satellite & space** | links, dishes, low-noise receivers |
| **Medical** | MRI RF coils, microwave ablation, imaging |
| **Industrial** | microwave heating, sensing, RFID |
| **Test & metrology** | VNAs, spectrum analyzers, EMC compliance |

## The throughline

A signal launched onto a **transmission line**, matched so it does not reflect
(**Smith chart**, matching networks), guided by **lines, waveguides, and
components** all described by **S-parameters**, amplified with low **noise figure**
and adequate **linearity**, radiated by an **antenna** (a dipole, patch, dish, or
steerable **phased array**), across a path whose loss the **Friis budget**
predicts - that is the whole chain, from a few centimeters of trace to a beam
across deep space. The frequencies climb into **mmWave**, the antennas multiply
into **MIMO arrays**, but the physics - **Maxwell's equations**, reflection, and
matching - never changes.

> **Practical insight:** master the four pillars - **transmission lines and
> matching, S-parameters, antennas, and the link budget** - and you can read,
> design, and debug essentially any RF system. The hardware changes; these
> fundamentals do not.

**Next:** the final check.
