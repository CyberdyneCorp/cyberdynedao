# Sensors for mobile robots

A robot that only dead-reckons drifts forever; to correct itself it must **sense the
world**. Each sensor has a characteristic strength and weakness, and good autonomy
comes from **fusing** complementary ones (next course). The core suite:

- **Wheel encoders** — measure wheel rotation → the raw input to **odometry**. High
  rate, cheap, accurate per step, but **drift** (slip, calibration). Proprioceptive
  (they sense the robot, not the world).
- **IMU (gyroscope + accelerometer)** — measures **angular rate** and **linear
  acceleration**. The gyro gives excellent **short-term heading** (far better than
  wheel-derived θ), but **integrating drift** (especially the accelerometer →
  position) makes it unusable alone over time. Fused with encoders it sharpens
  heading.
- **LiDAR** — fires laser pulses and times the return to build a precise **range
  scan** (2-D) or **point cloud** (3-D) of surrounding geometry. The gold standard
  for **mapping and localization** (great accuracy, works in the dark), but
  expensive and degraded by rain/dust/glass.
- **Cameras** — rich, cheap, dense data; enable **visual odometry**, **VSLAM**,
  object/lane detection and recognition. Passive and information-rich, but sensitive
  to **lighting**, textureless scenes, and they need heavy computation; a single
  camera gives no absolute scale (stereo or motion does).
- **GPS / GNSS** — gives an **absolute** global position (no drift!), the perfect
  complement to odometry's drift. But it's **coarse** (metres; cm with RTK),
  **slow**, and **fails indoors / in urban canyons / under foliage**. Outdoor only.
- **Sonar / ultrasonic, bump & cliff sensors** — cheap, short-range proximity and
  contact detection for obstacle avoidance and safety.

```
 SENSOR        gives            strength            weakness
 encoders      wheel motion     fast, cheap         drifts (odometry)
 IMU           rate, accel      great short-term θ  drifts when integrated
 LiDAR         range / cloud    precise geometry    cost; rain/glass
 camera        images           rich, cheap         lighting; compute; no scale
 GPS           global position  no drift, absolute  coarse, slow, no indoors
```

**The complementary-fusion idea** is the heart of robotic perception. **No single
sensor is enough.** Encoders + IMU give a smooth, high-rate but drifting pose
(*relative*); LiDAR/camera/GPS give slower, noisier but **drift-free** fixes
(*absolute*). Combine them — **odometry predicts between fixes, exteroceptive
sensors correct the drift** — and you get an estimate that is *both* smooth and
bounded. The mathematical machinery that does this fusing optimally (the Bayes
filter, Kalman/particle filters) is the entire **localization** course that follows.

Two more practical truths: every sensor reading is **noisy** (so we reason with
**probability**, not certainty — the next course's whole premise), and sensors must
be **time-synchronized and calibrated** (extrinsics: where each sensor sits on the
robot) before fusion makes sense. Pick sensors that **fail differently** so that
where one is weak, another is strong — that redundancy is what makes autonomy
robust. Next: turning these noisy readings into a confident estimate of *where the
robot is*.
