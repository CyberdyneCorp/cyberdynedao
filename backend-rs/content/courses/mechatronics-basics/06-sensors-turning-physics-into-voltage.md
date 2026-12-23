
# Sensors: turning physics into voltage

A **sensor** (transducer) converts a physical quantity into an electrical signal. The key specs are **sensitivity** (output per unit input, the slope), **range**, **resolution**, **linearity**, **accuracy** vs **precision**, and **bandwidth**. Everyday mechatronic sensors:

- **Potentiometer** — absolute angle/position as a resistance divider.
- **Strain gauge** — resistance change $\Delta R/R=GF\cdot\varepsilon$ (gauge factor $GF\approx2$) in a Wheatstone bridge; the heart of load cells.
- **Thermocouple / RTD / thermistor** — temperature.
- **Encoder** — incremental or absolute digital angle.
- **Accelerometer / gyro (MEMS IMU)** — motion and orientation.

Most sensors are modelled, near an operating point, by a linear calibration $y=S\,x+b$ where $S$ is sensitivity and $b$ an offset. Calibration finds $S$ and $b$ by fitting measured points.

```plot
{"title": "Linear sensor calibration (output vs measurand)", "xLabel": "measurand x", "yLabel": "output y (V)", "xRange": [0,10], "yRange": [0,5.5], "grid": true, "functions": [{"expr": "0.5*x + 0.2", "label": "y = S x + b", "color": "#16a34a"}]}
```

```python
import numpy as np
x = np.array([0, 2, 4, 6, 8, 10])         # applied measurand
y = np.array([0.21, 1.18, 2.22, 3.19, 4.20, 5.22])  # sensor volts
S, b = np.polyfit(x, y, 1)                 # least-squares calibration
print(f"sensitivity S = {S:.3f} V/unit, offset b = {b:.3f} V")
```

**Next:** acting on the world with actuators.
