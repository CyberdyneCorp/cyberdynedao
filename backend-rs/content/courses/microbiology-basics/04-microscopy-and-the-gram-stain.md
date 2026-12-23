
# Microscopy and the Gram stain

Microbes are smaller than the eye's limit, so microscopy is foundational.
**Bright-field** light microscopy resolves down to about 200 nm, set by
diffraction; **phase-contrast** reveals living unstained cells; **fluorescence**
labels specific molecules; and **electron microscopy** reaches nanometre
detail for ultrastructure.

The **Gram stain** (1884) is the single most important differential stain. The
sequence is crystal violet, iodine mordant, alcohol decolourisation, then
safranin counterstain. The thick peptidoglycan of **Gram-positive** cells traps
the crystal violet-iodine complex and stays purple; the thin wall of
**Gram-negative** cells loses it and takes up the pink safranin.

```mermaid
flowchart LR
  CV["Crystal violet (all purple)"] --> IOD["Iodine mordant"]
  IOD --> DEC["Alcohol decolorize"]
  DEC --> GPOS["Gram+ stays purple"]
  DEC --> GNEG["Gram- becomes colorless"]
  GNEG --> SAF["Safranin -> pink"]
```

Microscope resolution follows Abbe's limit
$d = \frac{\lambda}{2\,\text{NA}}$: shorter wavelength or higher numerical
aperture gives finer detail. Resolving power (1/d) rises linearly with
numerical aperture:

```plot
{"title": "Resolving power vs numerical aperture", "xLabel": "numerical aperture NA", "yLabel": "resolving power (relative)", "xRange": [0.1, 1.4], "yRange": [0, 3], "grid": true, "functions": [{"expr": "2*x", "label": "1/d ~ 2NA/lambda", "color": "#16a34a"}]}
```

**Next:** how we cultivate microbes in the lab.
