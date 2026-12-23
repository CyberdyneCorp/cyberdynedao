# MEMS & modern sensors

**MEMS** (micro-electro-mechanical systems) put tiny mechanical structures -
springs, masses, beams - on a silicon chip alongside the electronics. They made
motion sensing cheap and ubiquitous: the accelerometer in your phone costs cents
and is a microscopic mass on silicon springs.

## The motion sensors

| Sensor | Measures | MEMS principle | Found in |
|--------|----------|----------------|----------|
| **Accelerometer** | linear acceleration (and gravity) | mass on springs, capacitance changes | phones, airbags, fitness |
| **Gyroscope** | angular rate | vibrating mass, Coriolis force | drones, image stabilization |
| **Magnetometer** | magnetic field/heading | Hall or magnetoresistive | compass apps |

A MEMS accelerometer is a damped spring-mass: deflection is proportional to
acceleration (and at DC it reads **gravity**, which is how phones know "down").
Its response has a resonance like any spring-mass system - slide the damping:

```plot
{"title": "MEMS accelerometer frequency response (slide damping)", "xLabel": "frequency / resonance", "yLabel": "response", "xRange": [0.1, 3], "yRange": [0, 6], "grid": true, "controls": [{"name": "zeta", "range": [0.1, 1], "value": 0.7, "label": "damping ratio zeta"}], "functions": [{"expr": "1/sqrt((1 - x*x)^2 + (2*zeta*x)^2)", "label": "|H(f)|"}]}
```

## The IMU: fusion on a chip

Combine a 3-axis accelerometer + 3-axis gyro (+ often a magnetometer) and you get
an **inertial measurement unit** (IMU). On its own a gyro **drifts** and an
accelerometer is **noisy** - so the IMU runs **sensor fusion** (the complementary
or Kalman filter from earlier) to output a clean, drift-free orientation. This is
the heart of drone flight controllers, VR headsets, and pedestrian dead-reckoning.

## Other modern sensors

- **Pressure** - MEMS piezoresistive/capacitive diaphragms: altimeters, weather,
  blood-pressure cuffs, car manifold sensors.
- **Optical** - photodiodes and image sensors (CMOS cameras), time-of-flight
  (lidar, phone face-unlock), optical encoders.
- **Hall effect** - measures magnetic field via the Hall voltage; contactless
  current sensing, position/speed (every brushless motor), and proximity.

```mermaid
flowchart LR
  ACC["3-axis accel"] --> FUSE["fusion (Kalman / complementary)"]
  GYRO["3-axis gyro"] --> FUSE
  MAG["magnetometer"] --> FUSE
  FUSE --> ORI["orientation estimate"]
```

```matlab
% Hall sensor: output voltage proportional to field B and bias current I
Vhall = Kh * I * B;               % Kh = Hall coefficient / thickness
```

```python
Vhall = Kh * I * B                # Hall voltage from current I, field B
```

> **Practical insight:** MEMS sensors are cheap and tiny but have real offsets,
> temperature drift, and noise - they only become *trustworthy* after calibration
> and fusion. The magic of a phone's rock-steady orientation is mostly software.

**Next:** how all of this scales into real systems and standards.
