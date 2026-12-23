# Coherent optical communication & DSP

IM-DD throws away the optical phase. **Coherent detection** keeps it: the incoming
signal is mixed with a **local-oscillator laser**, so the receiver recovers the
full complex field — **amplitude and phase, on both polarizations**. That unlocks
two huge gains.

**More bits per symbol.** With phase available we use QAM constellations:
**QPSK** (2 bits/symbol), **16-QAM** (4), **64-QAM** (6) — and **polarization
multiplexing** doubles it again. A $400\,$G channel fits in one DWDM slot.

**DSP fixes the fiber in software.** Because the receiver has the full field, a
**digital signal processor** can *undo* impairments that used to be fatal:
chromatic dispersion and PMD are equalised numerically, and carrier-phase
recovery tracks laser phase noise. Dispersion compensation modules vanish.

```mermaid
flowchart LR
  SIG["incoming signal"] --> HYB["90° optical hybrid"]
  LO["local oscillator laser"] --> HYB
  HYB --> ADC["balanced detectors → ADC"]
  ADC --> DSP["DSP: CD/PMD equalize,\ncarrier recovery, demap"]
  DSP --> BITS["bits"]
```

The constellation packs more points as the format scales, but each point sits
closer to its neighbours, so higher-order QAM needs a *higher OSNR* — the same
OSNR currency from the amplifier lesson. Coherent + DSP is why modern long-haul
runs hundreds of Gb/s per wavelength over thousands of km.

**Next:** the nonlinear effects that ultimately cap how much you can push.
