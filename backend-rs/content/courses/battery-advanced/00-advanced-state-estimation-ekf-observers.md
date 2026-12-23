# Advanced state estimation: EKF & observers

The Intermediate course fused coulomb counting and OCV by hand. The production
answer is **model-based estimation**: run the cell's equivalent-circuit model in
software and correct it against the measured terminal voltage. Because OCV(SoC)
is **nonlinear**, the tool is the **extended Kalman filter (EKF)**.

## The state-space cell model

Take the first-order RC (Thevenin) model. The hidden **state** is the SoC and the
polarization voltage $V_1$; the **measurement** is terminal voltage:

$$\begin{aligned}
SoC_{k+1} &= SoC_k - \frac{\Delta t}{Q}\,I_k \\
V_{1,k+1} &= V_{1,k}\,e^{-\Delta t/(R_1 C_1)} + R_1\left(1 - e^{-\Delta t/(R_1 C_1)}\right) I_k \\
y_k &= \text{OCV}(SoC_k) - R_0 I_k - V_{1,k}
\end{aligned}$$

## The predict-correct loop

```mermaid
flowchart LR
  PRED["predict: propagate SoC, V1 with model + current"] --> MEAS["measure terminal voltage"]
  MEAS --> INNOV["innovation = measured - predicted voltage"]
  INNOV --> CORR["correct: nudge state by Kalman gain * innovation"]
  CORR --> PRED
```

The EKF **linearizes** OCV(SoC) at the current estimate (its slope
$\partial \text{OCV}/\partial SoC$ enters the measurement Jacobian), computes a
**Kalman gain** that weighs model trust against sensor noise, and corrects. It
converges to the truth even from a wrong start - watch the gain set how fast:

```plot
{"title": "EKF convergence from a bad initial SoC (slide measurement trust)", "xLabel": "time (s)", "yLabel": "SoC estimate error (%)", "xRange": [0, 200], "yRange": [-2, 22], "grid": true, "controls": [{"name": "L", "range": [0.005, 0.06], "value": 0.02, "label": "effective gain"}], "functions": [{"expr": "20*exp(-L*x)", "label": "error decays to zero"}]}
```

## Parameter identification

The model is only as good as $R_0, R_1, C_1$, and $Q$ - and they **change** with
SoC, temperature, and age. Engineers identify them offline (pulse tests:
apply a current step, fit the voltage response) and track them online (recursive
least squares, or a **dual/joint EKF** that estimates parameters alongside the
state). A pulse-relaxation response is what the fit keys on:

```plot
{"title": "Pulse test for parameter ID: voltage step (R0) then RC relax (R1,C1)", "xLabel": "time (s)", "yLabel": "terminal voltage (V)", "xRange": [0, 80], "yRange": [3.55, 3.85], "grid": true, "controls": [{"name": "tau", "range": [5, 30], "value": 12, "label": "RC time constant (s)"}], "functions": [{"expr": "3.8 - 0.08*(x<40) - 0.12*(x<40)*(1 - exp(-x/tau)) + 0.12*(x>=40)*exp(-(x-40)/tau)", "label": "pulse + relaxation"}]}
```

```matlab
% one EKF measurement update (scalar, conceptual)
dOCV = ocv_slope(soc);                  % d OCV / d SoC at current estimate
H = [dOCV, -1];                         % measurement Jacobian wrt [soc; v1]
K = P*H' / (H*P*H' + Rnoise);           % Kalman gain
x = x + K*(y_meas - y_pred);            % correct state
P = (eye(2) - K*H)*P;                   % covariance update
```

```python
import numpy as np
dOCV = ocv_slope(soc)                   # d OCV / d SoC
H = np.array([[dOCV, -1.0]])            # measurement Jacobian
K = P @ H.T / (H @ P @ H.T + Rnoise)    # Kalman gain
x = x + (K*(y_meas - y_pred)).ravel()   # correct state
P = (np.eye(2) - K @ H) @ P             # covariance update
```

> **Practical insight:** the EKF's secret is the OCV slope. On a flat LFP plateau
> that slope is nearly zero, so voltage tells the filter almost nothing about
> SoC - which is why LFP gauges lean harder on coulomb counting and rest-OCV
> re-anchoring.

**Next:** the heat side of the model - electro-thermal coupling.
