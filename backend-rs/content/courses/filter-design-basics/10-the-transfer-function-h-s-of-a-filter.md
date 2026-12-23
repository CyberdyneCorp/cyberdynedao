\
# The transfer function H(s) of a filter

Every linear filter is captured by one object: its **transfer function**

$$H(s) = \frac{N(s)}{D(s)} = \frac{b_m s^m + \dots + b_0}{a_n s^n + \dots + a_0},$$

a ratio of polynomials in the complex frequency $s = \sigma + j\omega$.

- The roots of the numerator $N(s)$ are the **zeros** — frequencies the filter
  *kills* (a notch sits on the $j\omega$ axis at its zero).
- The roots of the denominator $D(s)$ are the **poles** — they set the resonances
  and must lie in the **left half-plane** for the filter to be stable.
- The **order** $n$ is the number of poles; it fixes the ultimate roll-off,
  $-20n\,$dB/decade.

Evaluate $H$ on the imaginary axis, $s = j\omega$, to read the steady-state
**frequency response** $H(j\omega)$ — exactly the magnitude curves you have been
plotting. A second-order low-pass written this way gives the familiar shape:

```plot
{"title": "Magnitude of H(jω) for a 2nd-order low-pass (Q = 0.707)", "xLabel": "ω/ω₀", "yLabel": "|H|", "xRange": [0, 3], "yRange": [0, 1.2], "functions": [{"expr": "1/sqrt((1-x^2)^2 + (x*1.414)^2)", "label": "|H(jω)|", "color": "#2563eb"}], "points": [{"x": 1, "y": 0.707, "label": "ω₀ (−3 dB)", "color": "#dc2626", "size": 6}]}
```

From $H(s)$ you can read everything: the magnitude, the phase, the step response
and the stability. The rest of this track is about *choosing* $H(s)$ — its order
and pole-zero pattern — to meet a spec, then realising it in hardware.

**Next:** test what you have learned.
