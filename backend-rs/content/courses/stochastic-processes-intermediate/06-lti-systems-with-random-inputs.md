\
# LTI systems with random inputs

Pass a WSS process $X(t)$ through a **linear time-invariant** system with impulse
response $h(t)$ and frequency response $H(f)$. The output $Y(t)$ is also WSS, and
the second-order statistics transform cleanly.

```mermaid
flowchart LR
  X["WSS input X(t)<br/>PSD S_X(f)"] --> H["LTI system<br/>H(f), h(t)"]
  H --> Y["Output Y(t)<br/>S_Y(f) = |H(f)|^2 S_X(f)"]
```

**Mean** scales by the DC gain:

$$\mu_Y = \mu_X \int_{-\infty}^{\infty} h(t)\,dt = \mu_X\, H(0).$$

**PSD** — the single most useful formula in the field:

$$\boxed{\,S_Y(f) = |H(f)|^2\, S_X(f)\,}$$

The system shapes the input spectrum by its **squared magnitude response**.
Output power follows by integrating:

$$E[Y^2] = \int_{-\infty}^{\infty} |H(f)|^2\, S_X(f)\,df.$$

Feed **white noise** ($S_X = N_0/2$) into a one-pole low-pass filter
$|H(f)|^2 = 1/(1 + (f/f_c)^2)$ and the output spectrum takes the filter's shape:

```plot
{"title": "White noise shaped by an LTI low-pass: S_Y(f) = |H(f)|^2 N0/2", "xLabel": "frequency f", "yLabel": "S_Y(f)", "xRange": [-4, 4], "yRange": [0, 0.6], "controls": [{"name": "fc", "range": [0.5, 3], "value": 1, "label": "cutoff f_c"}], "functions": [{"expr": "0.5/(1 + (x/fc)^2)", "label": "S_Y(f)", "color": "#2563eb"}, {"expr": "0.5", "label": "input white noise", "color": "#dc2626"}]}
```

This is why every receiver's noise bandwidth is set by its filters — the theme of
the Advanced track's noise and matched-filter lessons.

**Next:** the special, fully tractable family of Gaussian processes.
