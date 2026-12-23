# Heights: ellipsoidal, orthometric and the geoid undulation

"Height" is ambiguous until you say **above what surface**. Geodesy uses
two very different heights, and confusing them is a classic, expensive
mistake.

- **Ellipsoidal height `h`** - height above the reference ellipsoid,
  measured along the ellipsoid normal. This is what **GNSS gives you
  directly**. It is a pure geometric quantity with no physical meaning:
  water does not necessarily flow from higher `h` to lower `h`.
- **Orthometric height `H`** - height above the **geoid** (mean sea level),
  measured along the curved plumb line. This is the height that matters
  physically - it is what levelling measures, what "elevation" on a
  topographic map means, and it determines which way water flows.

They are linked by the **geoid undulation `N`**, the separation between the
geoid and the ellipsoid at that point:

```text
Fundamental height relationship:

  h = H + N

  h = ellipsoidal height   (from GNSS)
  H = orthometric height   (elevation above mean sea level)
  N = geoid undulation     (geoid minus ellipsoid, can be + or -)

Example: a GNSS receiver reports h = 812.4 m.
A geoid model (e.g. EGM2008) gives N = -3.6 m at that point.
  H = h - N = 812.4 - (-3.6) = 816.0 m orthometric elevation.

Global N ranges roughly from -106 m (south of India) to +85 m (New Guinea).
```

So you never publish a GNSS ellipsoidal height as an elevation. You apply
a **geoid model** - a grid of `N` values such as EGM2008 or a regional
model like GEOID18 (US) or MAPGEO (Brazil) - to convert `h` to `H`.

```mermaid
graph TD
    GNSS["GNSS gives ellipsoidal height h"] --> MODEL["Apply geoid model N"]
    MODEL --> ORTHO["Orthometric height H equals h minus N"]
    ELL["Ellipsoid surface"] --> UND["Undulation N is geoid minus ellipsoid"]
    GEOID["Geoid mean sea level"] --> UND
    ORTHO --> USE["Elevation for maps and water flow"]
```

Remember: `h = H + N`. GNSS gives `h`; maps and physics want `H`; the
geoid model supplies `N` to connect them. Never report an ellipsoidal
height as an elevation.
