# Applications & use cases

Everything in this track powers real systems:

- **Audio** — equalizers are banks of band filters; MP3/AAC throw away
  spectrum your ear can't hear (FFT + masking); noise cancellation subtracts an
  estimated noise spectrum.
- **Biomedical** — ECG/EEG pipelines notch out 50/60 Hz mains hum and band-pass
  the physiological band; the FFT reveals heart-rate and brain-wave bands.
- **Communications** — modulation shifts a message up to a carrier frequency;
  matched filters (correlation = convolution) pull weak signals out of noise;
  OFDM (Wi-Fi, 5G, LTE) is built directly on the FFT.
- **Radar / sonar** — pulse compression and Doppler processing are convolutions
  and FFTs; the spectrum gives range and velocity.
- **Images** — 2-D convolution is blur/sharpen/edge-detect; JPEG compresses
  using the DCT, a cousin of the Fourier transform.
- **Control systems** — transfer functions, poles/zeros and Bode plots size
  and stabilise feedback loops (motors, drones, thermostats).

```mermaid
flowchart LR
  A["Acquire: sensor + ADC (sampling)"] --> B["Transform: FFT / Laplace / z"]
  B --> C["Process: filter / convolve / modulate"]
  C --> D["Act: audio out, control, decision"]
```

## The throughline

Sample a signal, look at its **spectrum**, shape it with an **LTI filter**
(convolution in time = multiplication in frequency), and reason about stability
with **poles and zeros**. Those four ideas — sampling, spectra, convolution,
poles/zeros — are the whole subject, and they recur in every domain above.

Whether you reach for MATLAB or Python, the workflow and the math are the same;
only the syntax changes.

**Next:** the final check.
