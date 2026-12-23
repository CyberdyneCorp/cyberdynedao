
# Stereochemistry: chirality and configuration

Molecules are 3D, and shape controls biology. A carbon with four different groups
is a **stereocenter**; a molecule non-superimposable on its mirror image is
**chiral**. The mirror-image pair are **enantiomers** — identical in ordinary
properties but opposite in optical rotation and often in biological activity (one
thalidomide enantiomer is sedative, the other teratogenic).

Configuration is named with **R/S** by the Cahn–Ingold–Prelog (CIP) priority
rules: rank the four groups by atomic number, view with the lowest priority away,
and read 1→2→3 clockwise (**R**) or counterclockwise (**S**).

Other relationships:

- **Diastereomers** — stereoisomers that are *not* mirror images (e.g. cis/trans,
  or molecules differing at one of several stereocenters); they have different
  physical properties.
- **Meso** compounds — have stereocenters but an internal mirror plane, so they
  are achiral overall.

A pure enantiomer rotates plane-polarized light by an amount proportional to
**enantiomeric excess**; a racemate (50:50) is optically inactive. Observed
rotation scales linearly with ee:

```plot
{"title": "Observed optical rotation vs enantiomeric excess", "xLabel": "enantiomeric excess (%)", "yLabel": "observed rotation (relative)", "xRange": [0, 100], "yRange": [0, 1.05], "grid": true, "functions": [{"expr": "x/100", "label": "rotation ∝ ee", "color": "#16a34a"}]}
```

```mermaid
flowchart TB
  SC["Stereocenter: 4 different groups"] --> CH["Chiral molecule"]
  CH --> EN["Enantiomers (mirror images, R vs S)"]
  CH --> DI["Diastereomers (not mirror images)"]
  CH --> ME["Meso: stereocenters but internal mirror → achiral"]
```

**Next:** check your understanding of mechanisms and stereochemistry.
