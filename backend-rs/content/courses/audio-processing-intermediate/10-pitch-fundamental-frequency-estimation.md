# Pitch & fundamental-frequency estimation

The **fundamental frequency** $f_0$ — the vocal-fold vibration rate, or a note's
base frequency — drives perceived **pitch**, intonation and melody. Estimating it
from a noisy, harmonic-rich signal is a classic, surprisingly hard problem.

A voiced sound is **quasi-periodic**: it nearly repeats every $T_0 = 1/f_0$
seconds. The main families of estimators:

- **Autocorrelation** — slide the signal against a delayed copy; the lag of the
  first strong peak (after lag 0) is the period $T_0$. Below, the autocorrelation
  of a periodic sound peaks again at the period — drag the candidate period:

```plot
{"title": "Autocorrelation peaks at the pitch period T0", "xLabel": "lag (samples)", "yLabel": "correlation", "xRange": [0, 10], "yRange": [-1.2, 1.2], "controls": [{"name": "T0", "range": [2, 6], "value": 4, "label": "candidate period T0"}], "functions": [{"expr": "cos(2*pi*x/4)*exp(-0.12*x)", "label": "autocorrelation r(lag)", "color": "#2563eb"}], "points": [{"xExpr": "T0", "yExpr": "cos(2*pi*T0/4)*exp(-0.12*T0)", "label": "candidate period", "color": "#dc2626", "size": 7}]}
```

- **Cepstrum** — take the FFT of the *log* spectrum; evenly spaced harmonics
  collapse to a single peak whose position is $T_0$.
- **YIN / pYIN** — a refined difference-function method, the modern default for
  monophonic pitch.

Pitfalls: **octave errors** (picking $2f_0$ or $f_0/2$), confusion in noise, and
unvoiced frames that have *no* pitch at all. Robust trackers add voicing
detection and temporal smoothing. $f_0$ feeds prosody analysis, auto-tune,
music transcription and the vocoders ahead.

**Next:** test what you've learned.
