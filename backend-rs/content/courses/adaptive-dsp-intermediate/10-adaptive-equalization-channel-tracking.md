# Adaptive equalization & channel tracking

A communication channel (a copper pair, a radio link, a disk read head) spreads
each transmitted symbol over time, so symbols collide — **inter-symbol
interference (ISI)**. An **equalizer** is an adaptive filter at the receiver that
*inverts* the channel and reopens the eye.

**Two phases.**

1. **Training.** The transmitter sends a sequence both ends know. The receiver
   uses those known symbols as the desired $d[n]$ and runs LMS/RLS until the
   equalizer $\approx C^{-1}(z)$, the channel inverse.
2. **Decision-directed tracking.** Once the eye is open, error rates are low, so
   the receiver trusts its own **hard decisions** $\hat d[n]$ as the desired signal
   and keeps adapting — following slow channel drift (temperature, motion) with no
   further training overhead.

For higher-order constellations, **blind** equalizers (e.g. the constant-modulus
algorithm, CMA) open the eye with *no* training at all, exploiting only a known
property of the signal.

**The trade-off equalizers can't escape.** A pure inverse $1/C(z)$ does kill ISI —
but where the channel has a deep null (large attenuation), the inverse has a huge
gain, **amplifying noise** at that frequency. So the equalizer balances ISI
against noise enhancement; the **MMSE equalizer** (the Wiener solution again)
explicitly minimises their sum rather than forcing ISI to exactly zero
(**zero-forcing**). Below, the inverse's gain spikes wherever the channel dips —
slide the null depth and watch the noise-enhancement spike grow:

```plot
{"title": "Equalizer gain |1/C| spikes where the channel C has a null (noise enhancement)", "xLabel": "frequency ω", "yLabel": "magnitude", "xRange": [0.01, 3.14], "yRange": [0, 8], "controls": [{"name": "d", "range": [0.3, 0.95], "value": 0.7, "label": "channel null depth"}], "functions": [{"expr": "abs(1 - d*cos(x))", "label": "channel |C(ω)|", "color": "#94a3b8"}, {"expr": "1/abs(1 - d*cos(x))", "label": "equalizer |1/C(ω)|", "color": "#2563eb"}]}
```

**Tracking** is where adaptive equalizers earn their keep: RLS for fast-fading
links, NLMS where cost matters, DFE (decision-feedback) structures for severe ISI.

**Next:** check your knowledge, then move from time to space — sensor arrays.
