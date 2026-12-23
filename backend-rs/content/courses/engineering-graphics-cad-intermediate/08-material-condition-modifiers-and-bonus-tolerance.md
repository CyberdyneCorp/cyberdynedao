
# Material condition modifiers and bonus tolerance

GD&T lets a tolerance depend on a feature's actual size through **material
condition modifiers**. **MMC** (maximum material condition, the M-in-circle) is
the size with the most material — the largest shaft, the smallest hole. **LMC**
is the opposite. **RFS** (regardless of feature size) applies the stated
tolerance at every size.

When position is specified **at MMC**, departing from MMC frees up **bonus
tolerance**: as a hole grows beyond its smallest size, the extra clearance is
added to the geometric tolerance.

$$t_{\text{total}} = t_{\text{geom}} + |D_{\text{actual}} - D_{\text{MMC}}|.$$

For a hole, MMC is the smallest hole, so a larger actual hole earns bonus:

```plot
{"title": "Bonus tolerance: total position tolerance vs hole size (MMC basis)", "xLabel": "actual hole diameter (mm)", "yLabel": "total position tolerance (mm)", "xRange": [10, 10.5], "yRange": [0, 0.8], "grid": true, "functions": [{"expr": "0.2 + (x - 10.0)", "label": "0.2 geom + bonus", "color": "#16a34a"}]}
```

```python
def total_position_tolerance(actual, mmc_size, geom_tol):
    bonus = abs(actual - mmc_size)      # departure from MMC
    return geom_tol + bonus

# Hole MMC = 10.00, geometric position tol 0.20 at MMC
print(round(total_position_tolerance(10.00, 10.00, 0.20), 3))  # 0.200 (no bonus)
print(round(total_position_tolerance(10.30, 10.00, 0.20), 3))  # 0.500 (0.30 bonus)
```

Bonus tolerance is "free" yield: it accepts more parts without compromising
function, because a bigger hole inherently has more clearance for the fastener.

```mermaid
flowchart LR
  MMC["Feature at MMC"] -->|"no departure"| T0["tolerance = geometric"]
  GROW["Hole grows toward LMC"] -->|"departure d"| TB["tolerance = geometric + d (bonus)"]
```

**Next:** combining all dimensions into a tolerance stack-up analysis.
