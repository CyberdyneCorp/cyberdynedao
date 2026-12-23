# The audio signal chain: mic to speaker

Every audio system — phone call, hearing aid, streaming app — is the same chain
turning sound into numbers, processing, and back to sound:

```mermaid
flowchart LR
  SRC["Sound source"] --> MIC["Microphone (acoustic → voltage)"]
  MIC --> PRE["Pre-amp + anti-alias low-pass"]
  PRE --> ADC["ADC (sample + quantize)"]
  ADC --> DSP["DSP (filter, EQ, compress, code)"]
  DSP --> DAC["DAC (numbers → voltage)"]
  DAC --> AMP["Power amp + reconstruction filter"]
  AMP --> SPK["Speaker (voltage → acoustic)"]
```

Stage by stage:

- **Microphone** — a transducer turning pressure into a small voltage.
- **Pre-amp + anti-alias filter** — boost the signal and remove anything above
  Nyquist *before* sampling (Lesson 2).
- **ADC** — the **analog-to-digital converter** samples and quantizes.
- **DSP** — everything digital: filtering, EQ, dynamics, effects, compression.
- **DAC** — the **digital-to-analog converter** turns numbers back into voltage,
  followed by a **reconstruction** low-pass that smooths the staircase.
- **Power amp + speaker** — drive a cone that pushes air, recreating sound.

The unifying idea: a **transducer** at each end, an ADC/DAC pair as the
digital boundary, and DSP doing the interesting work in between. Latency,
noise and distortion at any stage degrade the result — engineering is keeping
the chain clean end to end.

**Next:** test what you've learned.
