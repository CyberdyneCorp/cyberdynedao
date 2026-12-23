# Interior and exterior orientation

Photogrammetry splits a camera's parameters into two groups, and knowing
which is which is essential.

**Interior orientation (IO)** describes the camera *itself* - the geometry
inside it, independent of where it points:

- **Focal length** (principal distance) and **principal point** (cx, cy).
- **Lens distortion** - real lenses bend straight lines. The dominant term
  is **radial distortion**, modelled by coefficients k1, k2, k3 as a
  function of radius r from the principal point:

```text
    r^2 = (x - cx)^2 + (y - cy)^2
    x_corrected = x * (1 + k1*r^2 + k2*r^4 + k3*r^6)
    y_corrected = y * (1 + k1*r^2 + k2*r^4 + k3*r^6)
```

Finding these values is **camera calibration**. It is done once per
camera/lens (a calibration target, or **self-calibration** solved jointly
during processing).

**Exterior orientation (EO)** describes where the camera *was* for a given
photo - its **pose** in the world:

- **Position** (Xo, Yo, Zo) of the projective centre.
- **Attitude** - three rotation angles **omega, phi, kappa** (roll, pitch,
  yaw), assembled into the rotation matrix R.

So each photo has six EO unknowns (3 position + 3 rotation) plus the shared
IO. Drones give a first guess of EO from **GNSS** (position) and the **IMU**
(attitude); photogrammetry refines them.

```mermaid
graph TD
    CAM["Camera parameters"] --> IO["Interior orientation"]
    CAM --> EO["Exterior orientation"]
    IO --> FOCAL["Focal length and principal point"]
    IO --> DIST["Lens distortion k1 k2 k3"]
    EO --> POS["Position Xo Yo Zo from GNSS"]
    EO --> ATT["Attitude omega phi kappa from IMU"]
```

Remember: interior orientation is the camera's fixed personality; exterior
orientation is where it stood and looked for each shot. You calibrate the
first and solve the second per image.
