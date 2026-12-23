\
# From analog prototype to digital: the bilinear transform & IIR

To build a filter in software, take a known analog prototype $H(s)$ and map it to
a digital $H(z)$. The **bilinear transform** substitutes

$$s \;\leftarrow\; \frac{2}{T}\,\frac{1 - z^{-1}}{1 + z^{-1}},$$

which maps the entire left-half $s$-plane into the unit circle of the $z$-plane —
so a **stable analog filter becomes a stable digital one**. The result is an
**IIR** (infinite impulse response) filter: a recursive difference equation

$$y[n] = \sum b_k x[n-k] - \sum a_k y[n-k].$$

The mapping warps frequencies nonlinearly: $\omega_{analog} = \frac{2}{T}\tan(\omega_d/2)$,
so you **pre-warp** the critical frequency before transforming. The frequency
warping between digital and analog axes:

```plot
{"title": "Bilinear frequency warping ω_a = tan(ω_d/2)", "xLabel": "digital frequency ω_d (rad)", "yLabel": "analog frequency (norm.)", "xRange": [0, 3], "yRange": [0, 6], "functions": [{"expr": "x/2", "label": "linear (ideal)", "color": "#cbd5e1"}, {"expr": "sin(x/2)/cos(x/2)", "label": "tan(ω_d/2) (actual)", "color": "#2563eb"}]}
```

The analog-to-digital design pipeline:

```mermaid
flowchart LR
    SPEC([digital spec]) --> PW[pre-warp critical freqs]
    PW --> PROTO[analog prototype H of s]
    PROTO --> BLT[bilinear transform s to z]
    BLT --> HZ[H of z: IIR coefficients]
    HZ --> IMPL([difference equation in code])
```

IIR filters are efficient (few coefficients) but, unlike FIR, can be unstable if
mis-implemented and lack exactly linear phase — the same trade-offs that drive
the analog families reappear in digital form.

**Next:** put it all together in one design.
