# Jitter & phase-noise measurement

In high-speed and RF systems, the **purity of timing** is as important as amplitude.
**Jitter** (time-domain) and **phase noise** (frequency-domain) are two views of the
**same** imperfection — a clock or carrier whose edges/phase deviate from ideal —
and measuring them is advanced, demanding work.

**Jitter (time domain)** — the deviation of signal edges from their ideal positions
(you met it in the SI track). Measured on a high-bandwidth scope or a dedicated
**Time Interval Analyzer / BERT**, and decomposed:

- **Random jitter (RJ)** — Gaussian, unbounded (thermal); quoted as **RMS**, and
  extrapolated to a **peak-to-peak at a target BER** (e.g. ×14 for 1e-12).
- **Deterministic jitter (DJ)** — bounded, with causes: **periodic** (PJ, from
  coupling), **data-dependent** (DDJ/ISI), **duty-cycle distortion**.
- **Total jitter (TJ)** = combined, evaluated at a BER — the number that closes the
  horizontal eye.

Tools: the **eye diagram** and **jitter bathtub** (BER vs sampling position) show
the timing margin directly; **TIE (Time Interval Error)** tracks edge-by-edge
deviation.

**Phase noise (frequency domain)** — the same instability seen as **noise skirts**
around a carrier, quantified as **dBc/Hz** (power relative to the carrier, per Hz of
bandwidth) at an **offset frequency** from the carrier (e.g. −110 dBc/Hz at 10 kHz
offset). Measured with a spectrum/signal-source analyzer. Crucial for RF: phase
noise sets the noise floor of receivers, limits modulation accuracy (EVM), and
**integrating** the phase-noise curve over an offset range gives the **RMS jitter**
— directly linking the two domains.

**Why it's hard:** you're measuring **tiny timing deviations** (femtoseconds to
picoseconds) or noise **far below** the carrier (−100+ dBc/Hz), so the
**measurement instrument's own jitter/phase noise must be better than the device's**
— the same "the gear must out-perform the signal" rule as bandwidth and ENOB. Cross-
correlation techniques and very low-noise references are used to push the
measurement floor down.

The unifying insight: **jitter and phase noise are the time- and frequency-domain
faces of timing instability**, related by Fourier (integrate phase noise → jitter).
Advanced timing measurement is about driving the **instrument's own noise floor**
below the device's, then decomposing the result (RJ/DJ, or phase noise vs offset) to
predict link BER or RF performance. It's where measurement rigour meets the SI and
communications tracks.
