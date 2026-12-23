# System design example: detect a target at range R

Tie the track together by sizing a radar to **detect a 1 m² target at 50 km** with
$P_d = 0.9$, $P_{fa} = 10^{-6}$. Work in decibels, where the range equation is a
sum and difference of terms.

**1. Required SNR.** From detection theory, $P_d = 0.9$ at $P_{fa} = 10^{-6}$
(non-fluctuating target) needs roughly **13 dB** single-pulse SNR. Integrating
$n$ pulses relaxes the per-pulse requirement by about $10\log_{10} n$ dB.

**2. The link budget.** Start from

$$\text{SNR} = \frac{P_t\,G^2\,\lambda^2\,\sigma}{(4\pi)^3\,R^4\,k T_s B\,L}.$$

Pick a band — say **X-band**, $\lambda = 3$ cm — for a compact high-gain antenna.
Choose $G$, $B$ (which also fixes range resolution $\Delta R = c/2B$), system
noise $kT_sB$ and a loss budget $L$ (atmosphere + processing). Solve for the $P_t$
that yields ≥ 13 dB SNR at 50 km, then verify the implied transmitter is feasible.

**3. Confront the $R^4$ wall.** Detection SNR collapses as $1/R^4$. The plot shows
the SNR ratio vs range against the required detection threshold (≈ 20× linear,
i.e. 13 dB); the crossing is the achievable range. If 50 km falls short, the
cheapest levers are usually **integration** and **lower noise**, not raw power:

```plot
{"title": "Link budget: SNR ∝ 1/R⁴ crosses the detection threshold", "xLabel": "range (relative to design point)", "yLabel": "SNR (linear ratio)", "xRange": [0.4, 2.2], "yRange": [0, 120], "functions": [{"expr": "20/x^4", "label": "SNR ∝ 1/R⁴", "color": "#2563eb"}, {"expr": "20", "label": "required SNR ≈ 20 (13 dB)", "color": "#16a34a"}], "points": [{"x": 1, "y": 20, "label": "design point (50 km)", "color": "#dc2626", "size": 7}]}
```

**4. Choose PRF and waveform.** Set the PRF so $R_{\text{ua}} = c/2\,\text{PRF}$
clears 50 km (low enough) while keeping velocity coverage adequate (high enough) —
or stagger PRFs. Pick bandwidth for the needed range resolution and a chirp with
time-bandwidth product $\tau B$ large enough for both energy and resolution.

**5. Iterate.** Adjust gain, dwell, PRF and band until SNR, unambiguous range,
resolution and clutter rejection all close at once. That simultaneous balancing —
power vs antenna vs waveform vs processing — *is* radar system engineering.

**Next:** test what you've learned.
