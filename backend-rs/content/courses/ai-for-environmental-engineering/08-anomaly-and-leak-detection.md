# Anomaly and leak detection

Not every problem comes with labeled examples. You rarely have a tidy
dataset of "leaks" and "not leaks" to train on - leaks are rare, varied,
and often unrecorded. **Anomaly detection** solves this: learn what
**normal** looks like, then flag whatever deviates. It is mostly
**unsupervised**, which is exactly why it fits environmental monitoring.

Where it earns its keep:

- **Water distribution leaks** - a District Metered Area shows a rising
  **minimum night flow**; when demand should be near zero but flow is not,
  water is escaping.
- **Sensor faults** - a stuck, drifting, or spiking probe.
- **Illicit discharges** - a sudden conductivity or pH excursion in a sewer
  that fingerprints an industrial dump.
- **Process upsets** - a treatment stage sliding out of its normal band.

Methods, from simple to learned:

- **Statistical thresholds** - control charts, the classic **3-sigma** rule:
  flag a point more than three standard deviations from the rolling mean.
- **Isolation Forest** - isolates outliers because they are "few and
  different"; robust and needs no labels.
- **Autoencoders** - a neural net trained to reconstruct normal data; a
  large **reconstruction error** means "this does not look normal".

The core statistical idea in one formula:

```text
Rolling z-score anomaly flag (control-chart logic):

    z_t = ( x_t - mean_window ) / std_window

    flag if |z_t| > 3      (a "3-sigma" excursion)

Leak-specific signal in a District Metered Area:
    minimum night flow rising over days, with no legitimate demand,
    indicates a background leak growing in the network.
```

And an unsupervised detector in a few lines:

```python
from sklearn.ensemble import IsolationForest

# expected fraction of anomalies; no labels needed
detector = IsolationForest(contamination=0.01, random_state=0)
df["anomaly"] = detector.fit_predict(df[["flow", "pressure", "conductivity"]])
alerts = df[df["anomaly"] == -1]     # -1 marks the outliers
```

The engineering catch is the **threshold trade-off**: too sensitive floods
operators with false alarms until they ignore the system; too lax misses
real leaks. Tune it against the real cost of a missed event versus a false
alarm, and always give a human the context to confirm.

```mermaid
graph TD
    STREAM["Live sensor stream"] --> NORMAL["Learn normal behavior"]
    NORMAL --> SCORE["Score each new point"]
    SCORE --> OK["Within normal band"]
    SCORE --> FLAG["Deviation flagged"]
    FLAG --> TRIAGE["Human triage and confirm"]
    TRIAGE --> ACTION["Dispatch or dismiss"]
```

Remember: model normal, flag the deviation, and tune sensitivity to the
real cost of misses versus false alarms - the alert is a prompt for a human,
not a verdict.
