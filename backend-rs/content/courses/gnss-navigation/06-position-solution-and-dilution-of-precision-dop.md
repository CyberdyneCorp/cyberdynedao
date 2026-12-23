# Position solution and dilution of precision (DOP)

The four pseudorange equations are **non-linear** (distance involves a
square root), so receivers solve them by **linearizing** around an initial
guess and iterating - a least-squares fix. Starting from a guessed
position, you compute the predicted ranges, compare to the measured ones,
and correct. Written in matrix form, one iteration is:

```text
delta_x = (G^T G)^-1 G^T * delta_rho

  delta_rho   measured minus predicted pseudoranges (the residuals)
  G           geometry matrix - unit vectors from receiver to each
              satellite, with a 1 in the clock column
  delta_x     the correction to [x, y, z, clock_bias]
```

You repeat until the correction is tiny. With more than four satellites
the system is **over-determined** and least squares finds the best fit.

The interesting part is that same **geometry matrix G**. It captures where
the satellites sit in the sky, and it decides how much the unavoidable
ranging noise gets amplified into position error. That amplification is
called **Dilution of Precision (DOP)** and it comes straight from G:

```python
import numpy as np

# G rows: [-ux, -uy, -uz, 1] unit line-of-sight vectors + clock column
Q = np.linalg.inv(G.T @ G)     # cofactor matrix
gdop = np.sqrt(np.trace(Q))            # Geometric DOP
pdop = np.sqrt(Q[0, 0] + Q[1, 1] + Q[2, 2])  # Position DOP
# position_error ~= PDOP * ranging_error
```

Lower DOP is better. Common flavours: **PDOP** (position), **HDOP**
(horizontal), **VDOP** (vertical), **TDOP** (time), **GDOP** (all
together). Rules of thumb: a PDOP under 2 is excellent, 2 to 5 is good,
above 6 is poor.

The intuition: satellites **spread wide across the sky** give strong,
well-conditioned geometry and low DOP. Satellites **bunched together**
give slivered intersections and high DOP - the same ranging noise now
smears position badly. Vertical accuracy is usually worse than horizontal
because you only see satellites above you, never below the horizon.

```mermaid
graph TD
    SPREAD["Satellites spread across sky"] --> LOW["Low DOP"]
    LOW --> GOOD["Small position error"]
    BUNCH["Satellites bunched together"] --> HIGH["High DOP"]
    HIGH --> BAD["Large position error"]
    NOISE["Ranging noise"] --> BOTH["Multiplied by DOP"]
    BOTH --> RESULT["Position error"]
```

Remember: the solution is least squares over the pseudoranges, and DOP -
purely a function of satellite geometry - tells you how kindly or cruelly
that geometry turns ranging noise into position error.
