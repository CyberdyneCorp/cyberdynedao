# The digital communication system

Every text, call, photo and stream travels the same pipeline: a **source** of
bits, encoded for protection, modulated onto a waveform, sent through a noisy
**channel**, and reconstructed at the far end. Digital communications is the art
of moving bits **reliably** and **efficiently** across an imperfect channel.

## The block diagram

```mermaid
flowchart LR
  SRC["source (bits)"] --> SC["source coder (compress)"]
  SC --> CC["channel coder (add redundancy)"]
  CC --> MOD["modulator"]
  MOD --> CH["channel (noise, fading)"]
  CH --> DEM["demodulator / detector"]
  DEM --> CD["channel decoder (correct errors)"]
  CD --> SD["source decoder (decompress)"]
  SD --> SINK["sink"]
```

Each block fights one enemy:

| Block | Job | Real example |
|-------|-----|--------------|
| Source coder | remove redundancy (compress) | JPEG, MP3, H.264 |
| Channel coder | add structured redundancy | LDPC in 5G, Reed-Solomon on a CD |
| Modulator | map bits to a transmittable waveform | QAM in Wi-Fi, QPSK on GPS |
| Channel | the physical medium | air, copper, fiber, deep space |
| Detector | decide which symbol was sent | the matched filter |

## Two figures of merit

Everything trades off between two numbers:

$$\eta_{bw} = \frac{R_b}{B} \;\left[\frac{\text{bits/s}}{\text{Hz}}\right], \qquad
\frac{E_b}{N_0} \;[\text{energy per bit over noise density}].$$

**Bandwidth efficiency** $\eta_{bw}$ says how many bits per second you pack into
each hertz; **$E_b/N_0$** says how much energy each bit needs to survive the
noise. The whole field is pushing both as far as physics allows.

## Same idea, two languages

```matlab
Rb = 1e6;        % 1 Mbit/s
B  = 500e3;      % 500 kHz
eta = Rb / B;    % 2 bits/s/Hz
```

```python
Rb = 1e6         # 1 Mbit/s
B = 500e3        # 500 kHz
eta = Rb / B     # 2 bits/s/Hz
```

**Next:** turning a real-world analog signal into bits -- sampling and PCM.
