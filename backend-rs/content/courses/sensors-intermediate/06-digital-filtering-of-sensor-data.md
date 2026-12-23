# Digital filtering of sensor data

Once the signal is sampled, you can clean it with **digital filters** - pure
arithmetic on the sample stream, with no drifting components and perfectly
repeatable behaviour. This is where most real noise reduction happens today.

## The moving average (a simple FIR filter)

Average the last $M$ samples. It is the simplest **low-pass** filter: smooths
noise, but blurs sharp edges and adds delay. A longer window smooths harder.
Averaging $M$ independent samples reduces random noise by $\sqrt{M}$:

```plot
{"title": "Noise reduction by averaging: residual noise vs window length M", "xLabel": "window length M (samples)", "yLabel": "relative noise", "xRange": [1, 64], "yRange": [0, 1.1], "grid": true, "functions": [{"expr": "1/sqrt(x)", "label": "noise scales as 1/sqrt(M)"}]}
```

## IIR filters: more punch, less compute

An **infinite impulse response** (IIR) filter feeds its own output back, so a few
coefficients give a sharp response. The simplest is the **exponential moving
average** (a one-pole low-pass):

$$y[n] = \alpha\,x[n] + (1 - \alpha)\,y[n-1].$$

Small $\alpha$ = heavy smoothing and slow response; large $\alpha$ = light
smoothing and fast response. Slide $\alpha$ to see how fast the filter chases a
step input:

```plot
{"title": "Exponential moving average step response (slide alpha)", "xLabel": "samples after step", "yLabel": "filter output", "xRange": [0, 40], "yRange": [0, 1.1], "grid": true, "controls": [{"name": "alpha", "range": [0.05, 0.8], "value": 0.2, "label": "smoothing factor alpha"}], "functions": [{"expr": "1 - pow(1-alpha, x)", "label": "EMA chasing a step"}]}
```

| Filter | Memory | Sharpness | Cost | Phase |
|--------|--------|-----------|------|-------|
| **Moving average** (FIR) | finite | gentle | $M$ adds | linear (good) |
| **EMA / IIR** | infinite | sharp per coeff | very cheap | nonlinear |

## A first taste of the Kalman filter

The **Kalman filter** is the optimal estimator when you have a **model** of how
the signal should evolve plus noisy measurements. Each step it **predicts** from
the model, then **corrects** with the new measurement, weighting the two by their
uncertainties (the **Kalman gain**). For a constant value it reduces to a clever
adaptive average; the full version (Advanced course) tracks moving states like
position and velocity.

```mermaid
stateDiagram-v2
  [*] --> Predict
  Predict --> Update: new measurement
  Update --> Predict: next step
  Update --> [*]
```

```matlab
% Exponential moving average over a noisy vector x
alpha = 0.2; y = zeros(size(x)); y(1) = x(1);
for n = 2:numel(x)
    y(n) = alpha*x(n) + (1-alpha)*y(n-1);
end
```

```python
import numpy as np
alpha = 0.2
y = np.zeros_like(x); y[0] = x[0]
for n in range(1, len(x)):
    y[n] = alpha*x[n] + (1-alpha)*y[n-1]
```

> **Practical insight:** every filter trades **noise reduction for delay**. More
> smoothing always means more lag - choose the lightest filter that meets your
> noise spec, especially in a control loop where lag causes instability.

**Next:** the whole acquisition system - interfaces and DAQ.
