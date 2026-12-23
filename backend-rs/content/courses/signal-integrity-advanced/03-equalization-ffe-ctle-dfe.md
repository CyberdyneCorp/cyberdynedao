# Equalization: FFE, CTLE & DFE

If the channel is a low-pass filter that closes the eye, **equalization** is the
inverse filter that opens it back up — boosting the high frequencies the channel
attenuated (or cancelling the resulting ISI). It's what makes multi-gigabit links
possible over lossy copper. Three workhorses, used together:

- **FFE — Feed-Forward Equalizer (TX, also called pre-emphasis/de-emphasis).** A
  short digital FIR filter at the **transmitter** that **pre-distorts** the signal:
  it **boosts the edges** (or de-emphasizes steady bits) so that, after the channel
  flattens them, the received signal is correct. Simple and effective, but it
  **can't add power** — boosting highs effectively cuts the lows, and it amplifies
  nothing the channel already killed entirely.

- **CTLE — Continuous-Time Linear Equalizer (RX).** An **analog** filter at the
  **receiver** with a high-frequency peaking response that **mirrors the inverse**
  of the channel's loss — flattening the overall response. Low-power and handles a
  lot of loss, but, being linear, it **also boosts high-frequency noise and
  crosstalk**.

- **DFE — Decision-Feedback Equalizer (RX).** A **non-linear** equalizer: it uses
  the **already-decided previous bits** to subtract their known ISI contribution
  from the current bit. Because it feeds back *decisions* (not the noisy signal),
  it cancels ISI **without amplifying noise** — its key advantage — but it can
  **propagate errors** (a wrong decision corrupts the next) and can't fix
  **pre-cursor** ISI (only post-cursor).

A real link **stacks** them: **TX FFE + RX CTLE + RX DFE**, often **adaptive**
(coefficients auto-tuned to the specific channel during link training, e.g. PCIe
equalization negotiation).

```
TX:  data → FFE (pre-emphasis) → channel (loss) → RX: CTLE (analog boost) → DFE (ISI cancel) → CDR
```

The conceptual takeaway: the channel and the equalizer are **co-designed** so their
**combined** response is flat enough to meet the BER target. Equalization trades
silicon complexity and power for the ability to push more bits through cheap, lossy
copper — which is why every modern SerDes is mostly equalization. You'll see TX
pre-emphasis sharpen a smeared pulse next.
