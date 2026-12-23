# The superheterodyne receiver

A radio must select one station out of many, amplify a microvolt signal by a
million, and demodulate it — across a wide tuning range. Doing all that at the
incoming (RF) frequency is hard, because a sharp, high-gain filter that *also*
re-tunes is impractical. The **superheterodyne** receiver, the standard since the
1930s, solves this by shifting *every* station down to one fixed **intermediate
frequency (IF)**, where filtering and gain are easy:

```mermaid
flowchart LR
  ANT["antenna"] --> RFA["RF amp + preselect filter"]
  RFA --> MIX["mixer ×"]
  LO["local oscillator (tunable): fLO = fRF + fIF"] --> MIX
  MIX --> IF["IF filter + amp (fixed fIF)"]
  IF --> DET["detector / demodulator"]
  DET --> AUD["audio amp"]
  AUD --> SPK["speaker"]
```

The trick is **mixing**: multiplying the RF by a local-oscillator (LO) tone
produces sum and difference frequencies. The **difference**,
$f_{\mathrm{IF}} = |f_{\mathrm{RF}} - f_{\mathrm{LO}}|$, is the fixed IF. To tune
a different station you only re-tune the LO so the difference stays at the IF; the
expensive IF filter and IF amplifier never change.

Standard IF values: $455\text{ kHz}$ for AM broadcast, $10.7\text{ MHz}$ for FM.
Concentrating gain and selectivity at one frequency gives the receiver its
sensitivity (weak-signal reach) and selectivity (rejecting adjacent stations).

**Next:** the price of mixing — the image frequency.
