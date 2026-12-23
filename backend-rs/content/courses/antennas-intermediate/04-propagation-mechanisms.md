# Propagation mechanisms

Friis assumed empty space. Real environments — cities, buildings, terrain — bend,
bounce, and block radio waves through four mechanisms, and understanding them
explains why real coverage looks nothing like a clean 1/d² circle.

- **Reflection** — waves bounce off surfaces **large** compared to λ (ground,
  buildings, walls). The reflected wave's phase can **add to or cancel** the direct
  wave at the receiver. Reflection off the ground is so important it gets its own
  model (the two-ray, next lab).
- **Diffraction** — waves **bend around edges** and over obstacles (hilltops,
  rooftops, corners), via **Huygens' principle** — which is why you get (weak)
  signal in the **shadow** behind an obstacle, not a sharp black shadow. Modeled by
  **knife-edge diffraction** and **Fresnel zones** (keep the first Fresnel zone
  clear for a good link). Diffraction is what lets signals reach NLOS (non-line-of-
  sight) receivers, more effectively at **lower frequencies**.
- **Scattering** — waves hitting objects **small** or **rough** relative to λ
  (foliage, rain, street furniture, rough walls) **re-radiate in many directions**,
  spreading energy. Rain scattering is a serious impairment at high frequency
  (rain fade at Ku/Ka-band and mmWave).
- **Absorption** — materials (walls, foliage, the atmosphere — notably the **O₂ and
  H₂O absorption peaks**, e.g. ~60 GHz oxygen) **attenuate** the wave, converting RF
  to heat. Worse at higher frequency and through dense materials.

**The combined result: multipath.** A transmitted signal reaches the receiver via
**many paths** — direct, reflected, diffracted, scattered — each with a different
**delay, amplitude, and phase**. At the receiver they **sum vectorially**, and
depending on the phases they **constructively or destructively interfere**:

```
TX ──direct──────────────► RX
   ╲reflected (ground)╱        the RX sums all arriving copies:
    ╲   ╱diffracted            sometimes they reinforce (peak),
     ╲ ╱  (rooftop)            sometimes cancel (deep fade)
```

This produces **fading** (rapid signal variation over small distances/time) and
**delay spread** (the signal smears in time, causing inter-symbol interference) —
the defining challenges of mobile radio (next lesson). It's also why moving a phone
a few centimeters can change reception, and why **frequency** matters so much:
**lower frequencies** diffract and penetrate better (wide coverage, sub-GHz), while
**higher frequencies** are blocked easily and rely on reflections and LOS (mmWave).

The takeaway: real propagation is **reflection + diffraction + scattering +
absorption**, combining into **multipath** that both **extends** coverage (into
shadows, via bounces) and **degrades** it (fading, delay spread). You'll quantify
the most important reflection effect — the two-ray ground model — next.
