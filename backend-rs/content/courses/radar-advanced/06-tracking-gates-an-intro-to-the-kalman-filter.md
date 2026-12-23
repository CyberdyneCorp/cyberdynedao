# Tracking: gates & an intro to the Kalman filter

Detection finds a target *now*; **tracking** maintains its identity and estimates
its state (position, velocity) over many scans, smoothing noisy measurements and
predicting where it will be next.

**Gating.** Rather than test every detection against every track, the tracker
**predicts** each track's next position and opens a **range/Doppler gate** — a small
acceptance window — around the prediction. Only detections inside the gate are
candidate updates, which slashes the **data-association** problem (which plot
belongs to which track). When several plots compete, association rules (nearest
neighbour, or probabilistic methods) decide.

**The Kalman filter** is the workhorse estimator. It alternates two steps:

1. **Predict** — propagate the state and its uncertainty forward with a motion
   model (e.g. constant velocity).
2. **Update** — blend the prediction with the new measurement, weighted by their
   relative uncertainties via the **Kalman gain** $K$:

$$\hat{x} \leftarrow \hat{x}_{\text{pred}} + K\,(z - H\hat{x}_{\text{pred}}).$$

A noisy measurement → small gain (trust the model); a precise measurement → large
gain (trust the data). The estimate (red) tracks the true path (blue) while
filtering measurement noise:

```plot
{"title": "Tracking: filtered estimate follows the true trajectory", "xLabel": "time (scans)", "yLabel": "position", "xRange": [0, 10], "yRange": [0, 12], "functions": [{"expr": "x", "label": "true trajectory", "color": "#2563eb"}, {"expr": "x + 0.6*sin(2*x)/(1+0.4*x)", "label": "Kalman estimate (noise filtered)", "color": "#dc2626"}]}
```

Manoeuvring targets break the constant-velocity assumption, handled by tuning
process noise, interacting-multiple-model (IMM) filters, or the extended/unscented
Kalman filter for nonlinear range-angle measurements.

**Next:** the radar bands and what they sense.
