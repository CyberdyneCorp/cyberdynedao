# Feature extraction - buildings, vegetation, powerlines

With ground separated, the **non-ground** points describe the built and
natural world. Feature extraction assigns them to classes and turns them
into usable objects (building footprints, tree inventories, powerline
catenaries).

Useful per-point and neighbourhood cues:

- **Height above ground** (from the nDSM) - separates low clutter from
  tall objects.
- **Return structure** - vegetation scatters the beam and produces
  **multiple returns**; a solid roof usually gives a **single return**.
- **Local geometry** via the covariance of a point's neighbourhood - its
  eigenvalues describe whether the neighbourhood is planar, linear or
  scattered:

```text
From neighbourhood eigenvalues L1 >= L2 >= L3 >= 0:

Planarity  = (L2 - L3) / L1     high on roofs and walls
Linearity  = (L1 - L2) / L1     high on wires and poles
Sphericity =  L3 / L1           high in scattered foliage

A roof plane -> high planarity; a powerline -> high linearity;
a tree crown -> high sphericity.
```

How the main features fall out:

- **Buildings** - clusters of tall, **planar**, single-return points.
  Region-grow planar patches, then trace and regularize the outline into a
  footprint polygon.
- **Vegetation** - tall points with **multiple returns** and high
  sphericity. Individual trees are found by locating local maxima in the
  CHM and segmenting crowns; height and canopy metrics feed forestry.
- **Powerlines** - thin, **linear**, elevated points forming long
  catenary curves between towers; high linearity plus height isolates them,
  and a catenary is fit for sag and clearance analysis:

```text
Powerline sag follows a catenary:
z(x) = z0 + a * (cosh(x / a) - 1)
where a = H / w (horizontal tension over cable weight per length).
Clearance = catenary height minus DTM below - critical for utilities.
```

```mermaid
graph TD
    NG["Non ground points"] --> FEAT["Compute height returns geometry"]
    FEAT --> PLAN["Planar single return"]
    FEAT --> SCAT["Multi return scattered"]
    FEAT --> LIN["Linear elevated thin"]
    PLAN --> BLD["Buildings footprints"]
    SCAT --> VEG["Vegetation tree crowns"]
    LIN --> PWR["Powerlines catenary sag"]
```

Remember: features emerge from **height plus local geometry plus return
structure**. Planar means building, scattered multi-return means
vegetation, thin and linear and elevated means powerline.
