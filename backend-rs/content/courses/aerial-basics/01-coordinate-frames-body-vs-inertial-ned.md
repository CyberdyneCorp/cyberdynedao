# Coordinate frames: body vs inertial (NED)

To talk about position, velocity, and orientation we need **reference frames** — and
in aerial robotics we always juggle (at least) **two**. Confusing them is the single
most common source of sign errors and crashes, so we pin them down carefully.

**The inertial (world) frame** is fixed to the earth — the stage on which the vehicle
moves. The aerospace convention is **NED**:

- **N** — x-axis points **North**,
- **E** — y-axis points **East**,
- **D** — z-axis points **Down** (toward the center of the earth).

NED is **right-handed** (N × E = D), and "down is positive" feels odd at first but is
deliberate: it makes **gravity a positive number** along +z and keeps the
right-handed math clean. Position `p = (p_N, p_E, p_D)` and velocity live here.

**The body frame** is bolted to the vehicle and moves with it. The standard
**FRD** convention:

- **x_b** points **Forward** (out the nose),
- **y_b** points **Right** (out the right side),
- **z_b** points **Down** (out the belly).

The rotors' thrust acts along **−z_b** (up, out the top), and the angular rates a
gyroscope measures — `p` (roll rate about x_b), `q` (pitch rate about y_b),
`r` (yaw rate about z_b) — are **body-frame** quantities.

```
        Inertial (NED)                Body (FRD)
            N (x)                        x_b  (Forward)
            │                             ╱
            │                            ╱
            └──── E (y)        Right ◄──●  (vehicle)
           ╱                            │
          D (z, down)                   z_b (Down)
```

**Why two frames?** Because **different quantities are natural in different frames**:

- **Forces** are easiest in the **body** frame — rotor thrust is always along −z_b no
  matter how the drone is tilted; aerodynamic drag, motor torques, all body-fixed.
- **Position and the goal** ("fly 10 m North") are natural in the **inertial** frame.
- **Gravity** is constant in the **inertial** frame (`[0, 0, g]` in NED) but rotates
  around as the body tilts.

So the central operation of flight dynamics is **transforming vectors between frames**:
thrust is generated in the body frame, but to predict where the drone *goes* we must
express it in the inertial frame and add gravity there. The mathematical object that
performs that transformation — encoding the vehicle's **orientation** — is the
**rotation (attitude)**, and getting it right is the heart of the next several
lessons. A vector `v_b` in the body frame becomes `v_i = R · v_b` in the inertial
frame, where `R` is the rotation matrix we build next.
