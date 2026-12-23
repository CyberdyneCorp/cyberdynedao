# Link budget & receiver sensitivity

A **link budget** adds up every gain and loss between transmitter and receiver
to check the signal arrives strong enough to be decoded. In decibels it is just
addition:

$$P_r = P_t + G_t + G_r - L_{\text{path}} - L_{\text{other}}\ \ [\text{dBm}].$$

The link **closes** if the received power exceeds the **receiver sensitivity** —
the weakest signal the receiver can decode at the required quality — plus a
**fade margin** for the bad moments.

Receiver sensitivity is set by **noise**. The noise floor is

$$N = kTB + \text{NF},$$

so wider bandwidth $B$ and a worse **noise figure** (NF) raise the floor and make
the receiver less sensitive. What ultimately matters is the **signal-to-noise
ratio** $\text{SNR} = P_r - N$, because — via Shannon — SNR caps the data rate:

```plot
{"title": "Shannon capacity: diminishing returns with SNR", "xLabel": "SNR (linear)", "yLabel": "capacity (bits/s per Hz, approx)", "xRange": [0, 100], "yRange": [0, 7], "functions": [{"expr": "0.66*sqrt(x)", "label": "C ≈ log2(1 + SNR) shape", "color": "#2563eb"}], "points": [{"x": 1, "y": 1, "label": "SNR = 1 → 1 bit/Hz", "color": "#dc2626", "size": 6}]}
```

(The axis is linear and `log` is unavailable, so the curve above uses a concave
$\sqrt{\cdot}$ proxy with the same diminishing-returns *shape* as the true
$\log_2(1+\text{SNR})$.)

The key engineering lever: every extra dB of margin costs power, antenna size or
range. Designing a system is balancing that budget.

**Next:** how the generations of cellular spent that budget differently.
