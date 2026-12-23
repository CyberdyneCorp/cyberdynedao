# Flash calculations

A **flash** is the fundamental separation calculation: a feed at some T and
P is brought to a drum where it splits into equilibrium **vapor** and
**liquid** streams. Every distillation stage, separator, and flowsheet
convergence loop is built on it. The classic case is the **isothermal
flash** - given feed composition z, and the drum T and P, find the vapor
fraction and the two product compositions.

Three relations define it, using the **K-value** `K_i = y_i / x_i`:

```text
Component balance:   z_i = V * y_i + (1 - V) * x_i     (per mole of feed)
Equilibrium:         y_i = K_i * x_i
Summation:           sum(y_i) = 1,  sum(x_i) = 1

V = vapor fraction (moles vapor per mole feed), between 0 and 1
```

Combining them gives the compositions in terms of V and the K-values:

```text
x_i = z_i / (1 + V * (K_i - 1))
y_i = K_i * x_i
```

Substituting into sum(y_i) - sum(x_i) = 0 yields the **Rachford-Rice
equation**, solved for V (it has one physical root and behaves well
numerically):

```text
Rachford-Rice:

f(V) = sum_i  [ z_i * (K_i - 1) / (1 + V * (K_i - 1)) ] = 0

Solve for V in [0, 1] by Newton's method or bisection.
```

Before solving, **bracket** the state: compute the **bubble point**
(sum(K_i * z_i) = 1 means V just above 0, all liquid) and the **dew point**
(sum(z_i / K_i) = 1 means V just below 1, all vapor). If the feed is
between them, a two-phase flash exists.

```python
import numpy as np
from scipy.optimize import brentq

z = np.array([0.5, 0.3, 0.2])     # feed mole fractions
K = np.array([3.0, 1.0, 0.35])    # K-values at drum T and P

def rachford_rice(V):
    return np.sum(z * (K - 1.0) / (1.0 + V * (K - 1.0)))

V = brentq(rachford_rice, 0.0, 1.0)     # vapor fraction
x = z / (1.0 + V * (K - 1.0))           # liquid composition
y = K * x                                # vapor composition
```

```mermaid
graph LR
    FEED["Feed z at T and P"] --> DRUM["Flash drum"]
    DRUM --> RR["Solve Rachford Rice for V"]
    RR --> XL["Liquid composition x"]
    RR --> YV["Vapor composition y"]
    XL --> LIQ["Liquid product"]
    YV --> VAP["Vapor product"]
```

Remember: a flash splits a feed into equilibrium vapor and liquid; the
**Rachford-Rice** equation solves for the vapor fraction, and every column
stage is essentially a flash repeated.
