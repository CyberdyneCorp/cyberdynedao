# The radar range equation

How much power comes back? Transmit power $P_t$ spreads over a sphere, is focused
by antenna gain $G$, illuminates a target of cross-section $\sigma$, and the
re-radiated power spreads back over another sphere to the antenna of effective
area $A_e$. Chaining those factors gives the **radar range equation**:

$$P_r = \frac{P_t\,G^2\,\lambda^2\,\sigma}{(4\pi)^3\,R^4}.$$

The headline is the $R^4$ in the denominator: the echo travels the spreading
loss **twice** (out and back), so received power falls as the *fourth power* of
range. Below, watch how brutally the echo collapses with distance:

```plot
{"title": "Received power falls as 1/R⁴", "xLabel": "range R (relative)", "yLabel": "received power (relative)", "xRange": [1, 6], "yRange": [0, 1.1], "functions": [{"expr": "1/x^4", "label": "Pr ∝ 1/R⁴", "color": "#2563eb"}], "points": [{"x": 1, "y": 1, "label": "reference range", "color": "#16a34a", "size": 7}, {"x": 2, "y": 0.0625, "label": "2× range → 1/16 power", "color": "#dc2626", "size": 7}]}
```

A practical consequence: doubling the **detection range** demands $2^4 = 16$
times more transmit power (everything else fixed). That is why radar designers
chase gain (bigger antennas), low-noise receivers and clever signal processing
rather than just brute-force power.

Rearranging for the maximum range gives

$$R_{\max} = \left[\frac{P_t\,G^2\,\lambda^2\,\sigma}{(4\pi)^3\,P_{r,\min}}\right]^{1/4},$$

where $P_{r,\min}$ is the smallest echo the receiver can detect — set by noise,
which we quantify in the SNR lesson.

**Next:** turning the echo's timing into a range measurement.
