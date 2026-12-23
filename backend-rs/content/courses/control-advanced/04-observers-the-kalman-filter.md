# Observers & the Kalman filter

State feedback needs the full state $\mathbf{x}$, but you usually measure only a
few outputs $\mathbf{y}$. An **observer** reconstructs the rest by running a
model in parallel and correcting it with the measurement error:

$$\dot{\hat{\mathbf{x}}} = A\hat{\mathbf{x}} + B\mathbf{u} + L\,(\mathbf{y} - C\hat{\mathbf{x}}).$$

The gain $L$ sets how fast the estimate $\hat{\mathbf{x}}$ chases the truth.

```mermaid
flowchart LR
  Y["measured y"] --> OBS["Observer: model + L(y - C xhat)"]
  U["u"] --> OBS
  OBS --> XH["state estimate xhat"]
  XH --> K["-K"] --> PLANT["Plant"]
  PLANT --> Y
```

## From observer to Kalman filter

If you account for **process noise** and **measurement noise** with their
covariances, the optimal $L$ is the **Kalman gain** - the observer becomes the
**Kalman filter**. It blends prediction and measurement by their relative
trust: noisy sensor -> lean on the model; noisy model -> lean on the sensor.

Pair an LQR controller with a Kalman-filter estimator and you have **LQG**
(Linear-Quadratic-Gaussian) control. The **separation principle** says you can
design the regulator and the estimator independently - a huge practical
simplification.

```matlab
L  = lqe(A, G, C, Qn, Rn);     % Kalman estimator gain
kf = kalman(sys, Qn, Rn);      % the filter object
```

```python
# Discrete Kalman step (predict / update):
# xhat = A@xhat + B@u;  P = A@P@A.T + Qn          # predict
# Kk = P@C.T @ inv(C@P@C.T + Rn)                  # gain
# xhat += Kk@(y - C@xhat);  P = (I - Kk@C)@P      # update
```

> **Practical insight:** the Kalman filter is everywhere - GPS/IMU sensor
> fusion, drone attitude, battery state-of-charge. Its tuning knobs are the
> noise covariances $Q_n, R_n$; getting them roughly right matters more than the
> exact model.

**Next:** controlling with constraints and a model of the future - MPC.
