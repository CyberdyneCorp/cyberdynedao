# Distillation fundamentals (McCabe-Thiele)

**Distillation** separates liquids by their **volatility difference**: boil
the mixture, and the vapor is richer in the more-volatile component. Do
this over and over up a column of trays and you concentrate the light
component at the top (**distillate**) and the heavy at the bottom
(**bottoms**). It is by far the most common industrial separation.

The equilibrium behind it is **vapor-liquid equilibrium (VLE)**. For an
ideal binary, **relative volatility** alpha captures how easy the split is:

```text
Relative volatility:
  alpha = (y_A / x_A) / (y_B / x_B)

VLE curve (constant alpha, ideal case):
  y_A = alpha x_A / (1 + (alpha - 1) x_A)

alpha = 1 means no separation (an azeotrope-like pinch); larger alpha means
an easier separation and fewer stages. Antoine equation vapor pressures
feed the K-values that give alpha.
```

The **McCabe-Thiele method** is the classic graphical design for a binary
column. Plot y vs x, draw the equilibrium curve, then draw two **operating
lines** from mass balances - one for the section above the feed (rectifying)
and one below (stripping) - plus a **q-line** for the feed condition. Step
off stairs between the operating line and the equilibrium curve; each step
is one **theoretical stage**.

```text
Rectifying operating line (above the feed), with reflux ratio R = L/D:
  y = (R / (R + 1)) x + x_D / (R + 1)

  R      = reflux ratio (returned liquid / distillate)
  x_D    = distillate composition
  Higher R -> operating line nearer the 45 degree line -> fewer stages but
  more energy. There is a trade-off between stages (capital) and reflux
  (energy). Minimum reflux R_min gives infinite stages; total reflux gives
  the minimum stages.
```

A quick stage-count feel using the Fenske equation at total reflux:

```python
import math
alpha = 2.5          # relative volatility (light/heavy)
xD = 0.95            # distillate light-key mole fraction
xB = 0.05            # bottoms light-key mole fraction
# Fenske minimum number of stages at total reflux:
num = math.log((xD/(1-xD)) * ((1-xB)/xB))
Nmin = num / math.log(alpha)
print(round(Nmin, 1))   # ~6.4 -> real column needs more, at finite reflux
```

```mermaid
graph TD
    FEED["Feed enters mid column"] --> RECT["Rectifying section above feed"]
    FEED --> STRIP["Stripping section below feed"]
    RECT --> COND["Condenser and reflux R"]
    COND --> DIST["Distillate light rich"]
    STRIP --> REB["Reboiler adds heat"]
    REB --> BOTT["Bottoms heavy rich"]
```

Remember: distillation exploits relative volatility; McCabe-Thiele steps
stages between the equilibrium curve and the operating lines, and reflux
ratio trades stages (capital) against energy.
