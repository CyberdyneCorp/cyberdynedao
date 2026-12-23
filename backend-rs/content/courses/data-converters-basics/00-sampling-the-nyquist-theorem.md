# Sampling & the Nyquist theorem

A data converter starts by **sampling**: reading a continuous signal $x(t)$ at
regular instants spaced by the **sample period** $T_s$, giving the sequence
$x[n] = x(nT_s)$. The rate is $f_s = 1/T_s$.

The **Nyquist-Shannon sampling theorem** says you can perfectly reconstruct a
signal **only if** you sample faster than twice its highest frequency:

$$f_s > 2 f_{\max}.$$

The threshold $f_s/2$ is the **Nyquist frequency**. Sample too slowly and
energy above $f_s/2$ folds back to a lower frequency you can no longer tell from
a real low-frequency tone — this is **aliasing**. The classic picture: a
high-frequency sine, sampled too sparsely, masquerades as a slow one.

```plot
{"title": "Aliasing: a fast tone read as a slow one", "xLabel": "time t", "yLabel": "amplitude", "xRange": [0, 6.283], "yRange": [-1.4, 1.4], "functions": [{"expr": "sin(7*x)", "label": "true 7 Hz signal", "color": "#2563eb"}, {"expr": "sin(x)", "label": "aliased 1 Hz (looks identical at the dots)", "color": "#dc2626"}], "points": [{"x": 0, "y": 0, "color": "#16a34a", "size": 5}, {"x": 1.047, "y": 0.866, "color": "#16a34a", "size": 5}, {"x": 2.094, "y": -0.866, "color": "#16a34a", "size": 5}, {"x": 3.142, "y": 0, "color": "#16a34a", "size": 5}, {"x": 4.189, "y": 0.866, "color": "#16a34a", "size": 5}, {"x": 5.236, "y": -0.866, "color": "#16a34a", "size": 5}]}
```

Both curves pass through every green sample, so once sampled they are
indistinguishable. The cure is an **anti-alias filter** before the sampler —
covered later in this course.

**Next:** turning samples into numbers — quantization.
