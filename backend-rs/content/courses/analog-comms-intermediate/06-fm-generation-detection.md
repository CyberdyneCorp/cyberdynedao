# FM generation & detection

**Generating FM.** The direct way uses a **voltage-controlled oscillator (VCO)**
whose output frequency is a linear function of an input voltage: feed it the
message and you get $f_i = f_c + k_f m(t)$ by construction. The indirect
(Armstrong) method builds a narrowband FM signal from a phase modulator, then
multiplies the frequency up to widen the deviation — trading hardware for better
frequency stability.

**Detecting FM** means turning frequency changes back into amplitude. Two classic
approaches:

- **Frequency discriminator** — a circuit whose output amplitude is proportional
  to input frequency (a differentiator followed by an envelope detector). It
  converts FM to AM, then detects the envelope. Cheap, but needs a **limiter**
  first to strip any residual amplitude variation.
- **Phase-locked loop (PLL)** — a feedback loop whose VCO tracks the incoming
  phase; the *control voltage* that keeps it locked is exactly the demodulated
  message. The dominant modern detector — robust and easy to integrate:

```mermaid
flowchart LR
  IN["FM input"] --> PD["phase detector"]
  PD --> LF["loop filter"]
  LF --> VCO["VCO"]
  VCO --> PD
  LF --> OUT["recovered m(t)"]
```

The PLL's loop filter output follows the instantaneous frequency, so it doubles
as the demodulator. Because FM has a **constant envelope**, the front end can hard
**limit** the signal — clipping away amplitude noise entirely before detection.
That noise-immunity is why FM sounds so much cleaner than AM.

**Next:** the receiver architecture that ties it all together.
