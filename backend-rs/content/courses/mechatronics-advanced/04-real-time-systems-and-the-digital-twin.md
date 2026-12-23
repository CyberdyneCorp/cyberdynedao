
# Real-time systems and the digital twin

A control law is only correct if it runs **on time**. A **real-time system** guarantees deadlines: in a **hard** real-time loop a late control update is a failure, not just slow. The control ISR must finish well inside its period $T_s$; the spare fraction is the **timing margin**. Designers budget worst-case execution time (WCET) and bound **jitter**, the variation in actual sample instants, because jitter injects effective noise into the derivative term.

An **RTOS** (FreeRTOS, Zephyr) schedules tasks by priority — **rate-monotonic** assigns higher priority to faster tasks; the loop runs in a high-priority task triggered by a timer, while logging and comms run lower.

A **digital twin** is a live, physics-based simulation of the machine, fed by its real sensor stream. It enables hardware-in-the-loop (HIL) testing, predictive maintenance and tuning controllers in software before touching metal.

```mermaid
flowchart LR
  PH[Physical machine] -->|sensor data| DT[Digital twin model]
  DT -->|predicted state| MON[Monitoring / maintenance]
  DT -->|safe tuning| CTL[Controller]
  CTL --> PH
```

```python
import numpy as np
Ts = 1e-3                                  # 1 kHz loop
exec_times = np.array([0.62, 0.71, 0.58, 0.95, 0.66])*1e-3  # measured WCET
margin = (Ts - exec_times.max())/Ts*100
print(f"worst-case CPU use {exec_times.max()/Ts*100:.0f}%, margin {margin:.0f}%")
```

**Next:** learning- and optimization-based control.
