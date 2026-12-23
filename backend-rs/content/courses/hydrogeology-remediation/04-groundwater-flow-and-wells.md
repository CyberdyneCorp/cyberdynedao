# Groundwater flow and wells

Groundwater flow is driven by differences in **hydraulic head (h)** - the
mechanical energy of water per unit weight, essentially the elevation to
which water rises in a well. Head has two parts: **elevation head**
(position) plus **pressure head** (depth of water in the well). Water always
flows from **higher head to lower head**.

Measure head in three or more wells and you can build a **potentiometric
(water-table) map** of head contours. Flow lines run perpendicular to the
contours, pointing downgradient - this tells you which way a contaminant
plume will move, which is the first thing you need to know at any site.

The **hydraulic gradient** is the head drop divided by the distance:

```text
Hydraulic gradient:
    i = (h1 - h2) / L

Transmissivity (aquifer-integrated conductivity):
    T = K * b        where b = saturated thickness (m)

Steady radial flow to a well (Thiem equation, confined aquifer):
    Q = 2 * pi * T * (h2 - h1) / ln(r2 / r1)

Worked example - three-well gradient:
    Well A head = 30.0 m,  Well B head = 29.4 m,  spacing L = 150 m
    i = (30.0 - 29.4) / 150 = 0.6 / 150 = 0.004
This 0.004 gradient feeds straight into Darcy's law for flow direction
and rate; flow is from A (high head) toward B (low head).
```

When you **pump a well**, you lower head at the well and create a **cone of
depression** - a downward funnel in the water table that radiates outward.
The drawdown (head decline) is largest at the well and decreases with
distance. The **radius of influence** is how far out the pumping is felt.

Two ideas are central to remediation:

- **Capture zone** - the region of the aquifer that eventually flows into a
  pumping well. Designing pump-and-treat is really designing a capture zone
  wide enough to contain the whole plume.
- **Aquifer tests (pumping tests)** - pump at a known rate, measure drawdown
  in observation wells over time, and back out T and storativity. Those
  parameters feed flow models like **MODFLOW**.

```mermaid
graph TD
    HEAD["Measure head in wells"] --> MAP["Potentiometric contour map"]
    MAP --> FLOW["Flow lines downgradient"]
    PUMP["Pump a well"] --> CONE["Cone of depression"]
    CONE --> CAPTURE["Capture zone forms"]
    CAPTURE --> CONTAIN["Contain the plume"]
    FLOW --> CONTAIN
```

Remember: head differences drive flow, contour maps reveal direction, and a
pumping well's capture zone is the tool that lets us intercept a plume.
