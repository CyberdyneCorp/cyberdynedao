# Traverses and planimetric surveys (error compensation)

A **traverse** (poligonal) is a connected series of survey lines whose
lengths and directions are measured, walking from a known point around
the property or corridor and (ideally) back to a known point. It is the
backbone of a **planimetric survey** - the 2D map of horizontal position.

For each line you convert distance and azimuth into coordinate
increments:

```text
Departure (East) and Latitude (North) of a line:
  dE = D * sin(Az)
  dN = D * cos(Az)

  D  = horizontal distance,  Az = azimuth of the line

Then walk the coordinates around:
  E_next = E_prev + dE
  N_next = N_prev + dN
```

Because every measurement has small errors, a **closed traverse** never
closes perfectly - when you sum all increments back to the start there is
a **misclosure**:

```text
Closure error and relative precision:
  eE = sum(dE),   eN = sum(dN)          (should be 0 for a closed loop)
  linear closure  e  = sqrt(eE^2 + eN^2)
  relative precision = e / perimeter  ->  express as 1 : (perimeter / e)

Example: eE = +0.030 m, eN = -0.040 m, perimeter = 1000 m
  e = sqrt(0.030^2 + 0.040^2) = 0.050 m
  relative precision = 0.050 / 1000 = 1 : 20000
```

NBR 13133 sets minimum precisions (for example 1:20000 for many surveys);
if you meet it, you **compensate** (adjust) the error back into the
coordinates. The simple, common method is the **Compass (Bowditch)
rule**, which distributes the misclosure to each line **in proportion to
its length**:

```text
Correction to a line of length D_i:
  correction_E,i = -eE * (D_i / perimeter)
  correction_N,i = -eN * (D_i / perimeter)
```

```mermaid
graph TD
    FIELD["Measure distances and azimuths"] --> INC["Compute dE and dN per line"]
    INC --> SUM["Sum increments around loop"]
    SUM --> ERR["Misclosure eE and eN"]
    ERR --> PREC["Relative precision check NBR 13133"]
    PREC --> ADJ["Compensate by Compass rule"]
    ADJ --> COORD["Adjusted coordinates"]
```

Remember: a good traverse is not one with **zero** error - it is one whose
error is **small enough** to meet spec and is then distributed fairly
across the lines.
