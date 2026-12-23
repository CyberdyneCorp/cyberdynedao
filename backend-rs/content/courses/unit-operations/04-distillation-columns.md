# Distillation columns

**Distillation** separates a liquid mixture by exploiting differences in
**volatility**: heat the mixture and the more volatile component
concentrates in the vapour, the less volatile in the liquid. Repeat the
partial vaporization and condensation on many **stages** stacked in a
column and you get a sharp separation - the workhorse of the refining and
petrochemical industries.

The key property is the **relative volatility** alpha = (y_A/x_A) /
(y_B/x_B). The larger alpha is, the easier the separation and the fewer
stages you need. Vapour rises, liquid falls, and they contact on **trays**
or **packing**; a **reboiler** boils the bottoms and a **condenser**
returns **reflux** to the top.

For a binary mixture the classic hand method is **McCabe-Thiele**: plot
the equilibrium curve and the operating lines, and step off the stages
between them. The **reflux ratio** R = L/D trades off against stages -
more reflux means fewer stages but more reboiler and condenser duty (more
energy). The two limits bound the design:

```text
Minimum stages (total reflux) - Fenske equation:
  N_min = ln[ (x_D/(1-x_D)) * ((1-x_W)/x_W) ] / ln(alpha)

Example: light-key purity x_D = 0.98, bottoms x_W = 0.02, alpha = 2.5
  ratio term = (0.98/0.02) * (0.98/0.02) = 49 * 49 = 2401
  N_min = ln(2401) / ln(2.5) = 7.78 / 0.916 = 8.5 stages

Minimum reflux (infinite stages) sets the other bound; the real design
runs at R = 1.2 to 1.5 times R_min, giving a finite stage count between
these limits (Gilliland correlation ties N and R together).
```

```mermaid
graph TD
    FEED["Feed enters mid column"] --> COL["Column with stages"]
    COL --> TOP["Vapour up to condenser"]
    TOP --> REFLUX["Reflux liquid returned"]
    TOP --> DIST["Distillate light product"]
    COL --> BOT["Liquid down to reboiler"]
    BOT --> BOILUP["Vapour boilup back up"]
    BOT --> BOTTOMS["Bottoms heavy product"]
```

Remember: separation is driven by relative volatility, the number of
stages and the reflux ratio trade against each other, and Fenske gives
the minimum stages at total reflux as an anchor for the real design.
