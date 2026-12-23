# Sensor fusion & estimation

No single sensor is perfect. **Sensor fusion** combines several imperfect sensors
into one estimate that is better than any of them alone - by playing each
sensor's strengths against the others' weaknesses. Your phone's orientation, a
drone's stability, and a car's self-driving stack all live or die by fusion.

## The complementary pair

The canonical example fuses a **gyroscope** and an **accelerometer** to estimate
tilt angle:

- The **gyro** gives smooth, fast angle changes but **drifts** slowly (integrating
  a small bias).
- The **accelerometer** gives a drift-free absolute angle but is **noisy** and
  corrupted by motion.

They fail in opposite frequency bands, so combine them in a **complementary
filter**: trust the gyro at high frequency, the accelerometer at low frequency.

$$\theta = \alpha\,(\theta + \dot{\theta}_{gyro}\,\Delta t) + (1 - \alpha)\,\theta_{accel}.$$

The two weighting curves cross over and always sum to one - that's why it's
called *complementary*:

```plot
{"title": "Complementary filter weighting vs frequency (slide blend alpha)", "xLabel": "frequency (relative)", "yLabel": "weight", "xRange": [0.01, 10], "yRange": [0, 1.05], "grid": true, "controls": [{"name": "fc", "range": [0.2, 3], "value": 1, "label": "crossover frequency"}], "functions": [{"expr": "x/sqrt(x*x + fc*fc)", "label": "gyro (high-pass)", "color": "#2563eb"}, {"expr": "fc/sqrt(x*x + fc*fc)", "label": "accel (low-pass)", "color": "#dc2626"}]}
```

## The Kalman filter

The **Kalman filter** is the optimal fusion engine for linear systems with
Gaussian noise. It carries a **state estimate** and its **uncertainty** (a
covariance), and each step:

1. **Predict** - advance the state with a motion model; uncertainty grows.
2. **Update** - blend in the new measurement, weighted by the **Kalman gain** $K$,
   which leans toward whichever (prediction or measurement) is more trusted.

$$K = \frac{P^-}{P^- + R}, \qquad \hat{x} = \hat{x}^- + K\,(z - \hat{x}^-).$$

```mermaid
stateDiagram-v2
  [*] --> Predict
  Predict --> Update: measurement z
  Update --> Predict: next time step
```

A 1-D Kalman filter converging on a true constant from noisy measurements - the
estimate settles, and the uncertainty (shaded idea) shrinks each step:

```plot
{"title": "1-D Kalman estimate converging to a true value of 10", "xLabel": "step", "yLabel": "value", "xRange": [0, 12], "yRange": [6, 14], "grid": true, "functions": [{"expr": "10", "label": "true value", "color": "#16a34a"}], "series": [{"points": [[1, 8.2], [2, 11.8], [3, 9.1], [4, 10.9], [5, 9.4], [6, 10.6], [7, 9.7], [8, 10.3], [9, 9.9], [10, 10.1]], "label": "noisy measurements", "color": "#94a3b8"}, {"points": [[1, 8.2], [2, 9.6], [3, 9.5], [4, 9.9], [5, 9.8], [6, 10.0], [7, 9.9], [8, 10.0], [9, 10.0], [10, 10.0]], "label": "Kalman estimate", "color": "#dc2626"}]}
```

```matlab
% One complementary-filter step (dt seconds)
alpha = 0.98;
theta = alpha*(theta + gyro*dt) + (1-alpha)*accel_angle;
```

```python
alpha = 0.98
theta = alpha*(theta + gyro*dt) + (1-alpha)*accel_angle
```

> **Practical insight:** the complementary filter is a cheap, intuitive cousin of
> the Kalman filter - one tuning knob, no matrix algebra, and it runs on the
> smallest microcontroller. Reach for full Kalman only when you need optimality
> or are tracking several coupled states.

**Next:** keeping a sensor honest over its life - calibration and compensation.
