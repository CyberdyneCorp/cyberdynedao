
# A full mechatronic design project

Tie the track together with an integrated project: a **self-balancing two-wheeled robot** (an inverted pendulum on wheels). It exercises every layer — mechanics, sensing, computing, control — and fails loudly if any layer is weak.

The **design flow** follows the V-model: requirements (stay upright, follow a speed command) -> system design (state $[\text{tilt},\dot{\text{tilt}},\text{pos},\dot{\text{pos}}]$, 200 Hz loop) -> domain design -> integration -> verification.

Each layer maps to the track: an **IMU** (sensor) feeds a **complementary/Kalman filter** (fusion) for tilt; an **MCU** runs the loop on a **timer ISR** (real-time); a **state-feedback / LQR** law (control) computes wheel torque; **PWM + H-bridge** (actuation) drives the motors; an **encoder** closes the position loop; **I2C/SPI** carry sensor data.

```mermaid
flowchart LR
  IMU[IMU + encoders] --> KF[Kalman filter]
  KF --> LQR[LQR / state feedback]
  LQR --> PWM[PWM H-bridge]
  PWM --> M[Motors + wheels]
  M --> PLANT[Robot body]
  PLANT --> IMU
```

```python
import numpy as np
# Inverted-pendulum-on-cart linearisation -> LQR balancing gain
from scipy.linalg import solve_continuous_are
A=np.array([[0,1,0,0],[16,0,0,0],[0,0,0,1],[-2,0,0,0]])
B=np.array([[0],[-1.5],[0],[0.8]])
Q=np.diag([10,1,1,1]); Rr=np.array([[0.1]])
P=solve_continuous_are(A,B,Q,Rr)
K=np.linalg.inv(Rr)@B.T@P
print("balancing gain K =", K.round(2))
```

The lesson: a mechatronic system succeeds at the **interfaces**, when each discipline's design respects the others.

**Next:** check what you have learned.
