
# Sensor fusion and the Kalman filter

Real sensors are noisy and incomplete: a gyro drifts, an accelerometer is noisy, an encoder is precise but only relative. **Sensor fusion** combines them into a better estimate than any one alone. The optimal linear-Gaussian fuser is the **Kalman filter**, which tracks both a state estimate $\hat x$ and its covariance $P$.

Each cycle has two stages. **Predict** rolls the model forward:
$$\hat x^- = F\hat x + Bu,\qquad P^- = FPF^\top + Q.$$
**Update** corrects with the measurement via the Kalman gain $K$:
$$K = P^-H^\top(HP^-H^\top + R)^{-1},\quad \hat x = \hat x^- + K(z - H\hat x^-),\quad P=(I-KH)P^-.$$
$Q$ is process noise (model trust), $R$ is measurement noise (sensor trust); $K$ blends them optimally. For nonlinear models the **EKF/UKF** linearise or sample around the estimate (the standard for IMU attitude and robot localisation).

```plot
{"title": "Estimate error covariance converging", "xLabel": "step", "yLabel": "trace(P)", "xRange": [0,12], "yRange": [0,1.1], "grid": true, "functions": [{"expr": "exp(-0.4*x)", "label": "uncertainty shrinks", "color": "#16a34a"}]}
```

```python
import numpy as np
F=np.array([[1,1.0],[0,1]]); H=np.array([[1.0,0]])
Q=np.eye(2)*1e-3; R=np.array([[0.1]])
x=np.zeros((2,1)); P=np.eye(2)
for z in [1.1, 1.9, 3.2, 3.9, 5.1]:        # noisy position reads
    x=F@x; P=F@P@F.T+Q                      # predict
    K=P@H.T@np.linalg.inv(H@P@H.T+R)        # gain
    x=x+K@(np.array([[z]])-H@x); P=(np.eye(2)-K@H)@P
print("pos,vel estimate:", x.ravel().round(2))
```

**Next:** designing controllers in state space.
