# Laser basics: stimulated emission and gain

A **laser** (Light Amplification by Stimulated Emission of Radiation) produces an
intense, narrow, **coherent** beam - one color, one direction, waves marching in
lockstep. Three ingredients make it work.

## 1. Stimulated emission

An excited atom can drop to a lower state by emitting a photon. **Stimulated
emission** is the magic: an incoming photon triggers the atom to emit a *second*
photon that is an exact clone - same wavelength, direction, and phase. One photon
becomes two identical ones; light is **amplified**.

## 2. Population inversion

Normally most atoms sit in the ground state and *absorb* light. To get net
amplification you need more atoms **excited** than not - a **population
inversion** - achieved by **pumping** energy in (electrically or optically). Only
then does stimulated emission win over absorption and the medium shows **gain**.

```mermaid
stateDiagram-v2
  [*] --> Ground
  Ground --> Excited: pump energy in
  Excited --> Ground: stimulated emission (clone photon)
  Excited --> Ground: spontaneous emission (random)
```

## 3. Optical feedback (the cavity)

Two mirrors form a **resonant cavity**: photons bounce back and forth through the
gain medium, each pass cloning more photons. One mirror is partly transparent and
lets a fraction out as the beam. Lasing starts once **gain exceeds loss** - the
**threshold**. Below threshold you get faint, incoherent light; above it, output
power climbs almost linearly with pump current. Slide the threshold current:

```plot
{"title": "Laser diode output power vs drive current (slide threshold)", "xLabel": "drive current (mA)", "yLabel": "optical output (mW)", "xRange": [0, 100], "yRange": [0, 30], "grid": true, "controls": [{"name": "Ith", "range": [10, 50], "value": 20, "label": "threshold current Ith (mA)"}], "functions": [{"expr": "(x>Ith)*0.4*(x-Ith)", "label": "P_out (L-I curve)"}]}
```

That kinked **L-I curve** (light vs current) is the signature of a **laser
diode** - the tiny semiconductor laser in every fiber transmitter, barcode
scanner, and laser pointer. It is basically an LED with mirrored end facets and
enough current to reach inversion and threshold.

## Why coherence matters

Spontaneous emission (an LED) sends photons every which way; stimulated emission
(a laser) makes them identical. That coherence lets a laser focus to a tiny spot
(cutting, surgery, reading a disc), stay one pure color (spectroscopy, sensing),
and carry data over long fibers without smearing.

```matlab
Ith = 20e-3; slope = 0.4;     % slope efficiency W/A -> 0.4 mW/mA
Idrive = 60e-3;
Pout = max(0, slope*(Idrive - Ith)*1e3);  % mW above threshold
```

```python
Ith, slope = 20e-3, 0.4       # threshold, slope efficiency
Idrive = 60e-3
Pout = max(0, slope*(Idrive - Ith)*1e3)   # mW above threshold
```

> **Real-world hook:** laser diodes read your data off fiber, scan barcodes,
> point in presentations, and pump the fiber amplifiers under the oceans.
> Big lasers cut steel and perform LASIK eye surgery.

**Next:** plot real optoelectronic spectra and responsivity in code.
