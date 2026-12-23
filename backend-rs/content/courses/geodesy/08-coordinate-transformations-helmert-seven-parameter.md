# Coordinate transformations (Helmert, seven-parameter)

Data on one datum often has to move to another - SIRGAS to WGS84, an old
local datum to a modern geocentric one. The workhorse is the **Helmert
(seven-parameter) similarity transformation**, which relates two sets of
ECEF cartesian coordinates with a rigid motion plus a uniform scale.

The seven parameters:

- **Three translations** `Tx, Ty, Tz` - shift of the origin (metres).
- **Three rotations** `Rx, Ry, Rz` - small tilts of the axes (arc-seconds).
- **One scale factor** `s` - a uniform stretch (parts per million, ppm).

For the small rotations of a datum shift, the linearised form is:

```text
Seven-parameter Helmert (position-vector convention):

  [ X' ]   [ Tx ]           [  1   -Rz   Ry ] [ X ]
  [ Y' ] = [ Ty ] + (1 + s) [  Rz   1   -Rx ] [ Y ]
  [ Z' ]   [ Tz ]           [ -Ry   Rx   1  ] [ Z ]

  Rx, Ry, Rz in radians (from arc-seconds: rad = arcsec * pi / 648000)
  s in ppm as a fraction: s = ppm * 1e-6

Special cases:
  - 3-parameter (Molodensky-Badekas simplified): Tx, Ty, Tz only
  - 4-parameter (2D Helmert): 2 translations, 1 rotation, 1 scale
```

Practical notes that trip people up:

- **Convention matters.** The *position-vector* and *coordinate-frame*
  conventions differ by the sign of the rotations. EPSG records which one a
  parameter set uses. Using the wrong sign gives a small, sneaky error.
- **Estimate from common points.** With at least three points known in both
  datums you can least-squares solve for the seven parameters.
- **Datum shifts are not exact.** A seven-parameter fit absorbs the bulk of
  the difference; residual distortions may need a grid (NTv2) for cm work.

```mermaid
graph LR
    SRC["Source datum ECEF"] --> HELM["Seven parameter Helmert"]
    HELM --> DST["Target datum ECEF"]
    P1["Three plus common points"] --> EST["Least squares estimate parameters"]
    EST --> HELM
    HELM --> GRID["Residuals need NTv2 grid for cm"]
```

Remember: Helmert with three translations, three rotations and one scale
moves coordinates cleanly between datums - just get the rotation sign
convention right and remember it is an approximation, not a perfect fit.
