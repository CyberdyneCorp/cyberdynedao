# Camera, coordinates and the virtual globe (ECEF)

You author in longitude and latitude, but the globe's math happens in a 3D
Cartesian frame. That frame is **ECEF** - **Earth-Centered, Earth-Fixed**
(the geocentric datum **EPSG:4978**). Its origin is the Earth's centre of
mass; the axes rotate *with* the Earth, so a fixed point on the ground keeps
constant coordinates:

```text
ECEF axes (metres from Earth's centre):
  X -> through the equator at the prime meridian (0 lon, 0 lat)
  Y -> through the equator at 90 deg East
  Z -> through the North Pole
```

To go from geographic (**lon L, lat B, height h**) on the WGS84 ellipsoid to
ECEF (**X, Y, Z**), with semi-major axis **a** and first eccentricity squared
**e2**:

```text
N = a / sqrt(1 - e2 * sin(B)^2)          (prime vertical radius)
X = (N + h) * cos(B) * cos(L)
Y = (N + h) * cos(B) * sin(L)
Z = (N * (1 - e2) + h) * sin(B)
WGS84:  a = 6378137.0 m,  e2 = 0.00669437999014
```

Cesium wraps this for you - `Cartesian3.fromDegrees(lon, lat, h)` returns the
ECEF vector - but knowing it explains why the globe behaves as it does.

The **camera** lives in the same frame. It has a **position** (an ECEF point),
an orientation (**heading, pitch, roll**), and a field of view. Flying the
camera is just moving that ECEF position and re-aiming it:

```javascript
// Fly the camera to an ECEF position looking down at a slight tilt
viewer.camera.flyTo({
  destination: Cesium.Cartesian3.fromDegrees(151.215, -33.856, 4000),
  orientation: {
    heading: Cesium.Math.toRadians(0),     // north
    pitch:   Cesium.Math.toRadians(-45),   // look down at 45 degrees
    roll:    0,
  },
});
```

Consequences worth remembering:

- **"Up" is local, not global** - up is away from the Earth's centre, so it
  differs at every location. Placing an upright model uses a **local
  east-north-up (ENU)** frame derived from its ECEF position.
- **Large coordinates, precision care** - ECEF values are millions of metres;
  32-bit floats lose precision, so engines subtract a local origin (relative
  to eye) before sending geometry to the GPU.
- **Great-circle reality** - straight lines in lon/lat are not straight in 3D;
  a flight path is a curve over the ellipsoid, computed in ECEF.

```mermaid
graph LR
    GEO["Longitude latitude height"] --> CONV["Ellipsoid to ECEF formula"]
    CONV --> ECEF["ECEF X Y Z metres"]
    ECEF --> CAMPOS["Camera position"]
    CAMPOS --> ORIENT["Heading pitch roll"]
    ORIENT --> VIEWM["View matrix"]
    ECEF --> ENU["Local east north up"]
    ENU --> UPRIGHT["Place upright models"]
```

Remember: geographic coordinates are for humans; ECEF Cartesian metres are
for the globe. The camera is an ECEF position plus an orientation, and "up"
is always local - away from the planet's centre.
