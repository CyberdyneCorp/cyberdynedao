# CW & FMCW radar

A **continuous-wave (CW)** radar transmits an unbroken tone. It measures velocity
beautifully (pure Doppler) but, having no timing marker, **cannot measure range**.
The fix is to *sweep* the frequency: **FMCW** (frequency-modulated continuous
wave) ramps the transmit frequency linearly over a bandwidth $B$ in time $T_c$.

Because the echo is delayed by the round-trip time, at any instant the received
ramp is offset from the transmitted ramp. Mixing them yields a constant **beat
frequency** proportional to range:

$$f_b = \frac{2 B}{c\,T_c}\,R \quad\Rightarrow\quad R = \frac{c\,T_c}{2 B}\,f_b.$$

The blue line is the transmitted up-chirp; the red line is the delayed echo — the
fixed vertical gap between them, read after mixing, is the beat frequency:

```plot
{"title": "FMCW: transmitted ramp and delayed echo → constant beat", "xLabel": "time (within one chirp)", "yLabel": "instantaneous frequency", "xRange": [0, 1], "yRange": [0, 1.2], "functions": [{"expr": "x", "label": "transmitted chirp", "color": "#2563eb"}, {"expr": "x-0.15", "label": "echo (delayed by τ)", "color": "#dc2626"}], "points": [{"x": 0.6, "y": 0.6, "color": "#2563eb", "size": 5}, {"x": 0.6, "y": 0.45, "label": "beat fb (gap)", "color": "#dc2626", "size": 5}]}
```

A real FMCW radar measures **range and velocity together**: a moving target adds a
Doppler term to the beat, so two or more chirps (a fast/slow-time grid) separate
the two. FMCW is cheap, low-power and dominant in **automotive radar** — the same
chirps reappear in pulse compression next.

**Next:** how chirps and the matched filter buy long range *and* fine resolution.
