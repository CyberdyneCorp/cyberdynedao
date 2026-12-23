# Altimetry, contour lines and earthwork volumes

Planimetry gives horizontal position; **altimetry** gives **height**.
Modeled together they describe the terrain surface, usually as a **DTM
(Digital Terrain Model)** built from a cloud of surveyed points.

**Contour lines (curvas de nivel)** connect points of equal elevation.
The vertical spacing between them is the **contour interval**; closely
spaced contours mean steep ground, widely spaced means flat. They let you
read slope and shape straight off a plan.

Civil earthwork asks: how much soil to **cut** or **fill** to reach the
design grade? Two classic volume methods:

**1. Average end area** - between two cross-sections a distance L apart:

```text
V = (A1 + A2) / 2 * L

Example: A1 = 12.0 m2, A2 = 18.0 m2, L = 20.0 m
  V = (12.0 + 18.0) / 2 * 20.0 = 15.0 * 20.0 = 300.0 m3
```

**2. Grid (borrow-pit) method** - overlay a grid on the site, take the
cut/fill height at each grid corner, and weight each height by how many
cells share it:

```text
V = (A_cell / 4) * ( sum(h1) + 2*sum(h2) + 3*sum(h3) + 4*sum(h4) )

  h1 = corner shared by 1 cell, h2 by 2 cells, etc.
  A_cell = area of one grid square
```

Cut and fill are often summarized in a **mass-haul** view to balance
earth movement and minimize hauling.

```mermaid
graph TD
    PTS["Surveyed height points"] --> DTM["Digital terrain model"]
    DTM --> CONT["Contour lines"]
    DTM --> XS["Cross sections"]
    XS --> AEA["Average end area volume"]
    DTM --> GRID["Grid method volume"]
    AEA --> CF["Cut and fill balance"]
    GRID --> CF
```

Remember: heights become a **surface**, the surface becomes **contours and
sections**, and sections become **volumes** - the numbers that drive
earthmoving cost.
