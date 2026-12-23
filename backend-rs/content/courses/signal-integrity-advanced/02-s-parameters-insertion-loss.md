# S-parameters & insertion loss

At gigahertz frequencies you can't probe voltages and currents directly inside a
network, so high-speed channels are characterised by **S-parameters** (scattering
parameters) — measured with a **Vector Network Analyzer (VNA)**. S-parameters
describe a network entirely in terms of **incident and reflected waves** at its
**ports**, which is exactly the language of the reflections you studied.

For a 2-port (e.g. a channel from TX to RX), the four S-parameters are:

- **S11 — return loss / input reflection.** How much of an incident wave bounces
  back from port 1. This is the **reflection coefficient Γ** vs frequency; you want
  it **low** (very negative in dB → little reflection → good match).
- **S21 — insertion loss / forward transmission.** How much signal gets **through**
  from port 1 to port 2. For a channel you want it **close to 0 dB** (low loss); at
  multi-Gbps it droops badly at high frequency (the loss/dispersion of earlier
  lessons).
- **S22** — output reflection (like S11, the other side).
- **S12** — reverse transmission (isolation).

S-parameters are quoted in **dB** vs frequency:

```
dB = 20 · log10(|S|)
S21 = 0 dB  -> lossless pass-through
S21 = -20 dB -> only 10% of the voltage gets through (big loss)
S11 = -20 dB -> good match (only 10% reflected)
```

The **insertion-loss profile S21(f)** *is* the channel's frequency response — read
off the loss at the **Nyquist frequency** (half the bit rate) to know how much
equalization you'll need. For differential channels there are **mixed-mode**
S-parameters (SDD21 = differential insertion loss, SCD21 = mode conversion, etc.)
that separately quantify the differential signal and the harmful diff↔common
conversion.

Why this matters: S-parameters are the **common currency** between measurement
(VNA), simulation (field solvers export S-parameter "Touchstone" files), and
link analysis. You hand an S-parameter channel model to a SerDes simulator, it
applies the equalization, and predicts the eye/BER. Mastering "read the S21 loss
and the S11 match vs frequency" is the core skill of advanced channel work.
