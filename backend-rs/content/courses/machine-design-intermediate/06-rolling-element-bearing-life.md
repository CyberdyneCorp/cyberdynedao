
# Rolling-element bearing life

Rolling-element bearings are selected, not designed from scratch, using
catalogue ratings. The **basic dynamic load rating** $C$ is the load giving one
million revolutions of rated life for 90% of bearings. The **L10 life** (the life
90% will reach) follows a power law:

$$L_{10} = \left(\frac{C}{P}\right)^{a}\ \text{(millions of revolutions)},$$

with $a=3$ for ball bearings and $10/3$ for roller bearings, and $P$ the
**equivalent dynamic load** $P=X F_r + Y F_a$ combining radial and axial forces.
Doubling the load cuts a ball bearing's life roughly eightfold:

```plot
{"title": "Ball-bearing L10 life vs load ratio C/P", "xLabel": "load ratio C/P", "yLabel": "L10 life (million revs)", "xRange": [1, 6], "yRange": [0, 220], "grid": true, "functions": [{"expr": "x^3", "label": "L10 = (C/P)^3", "color": "#16a34a"}]}
```

```python
def l10_hours(C, P, rpm, a=3.0):
    L10_rev = (C/P)**a          # million revolutions
    return L10_rev*1e6/(rpm*60.0)

C = 30e3      # N rated dynamic capacity
P = 8e3       # N equivalent load
rpm = 1500
print(f"L10 = {l10_hours(C, P, rpm):.0f} hours")
```

For non-standard reliability use the life-adjustment factor $a_1$ (e.g. $L_5$,
$L_1$). Hydrodynamic **journal** bearings are a different discipline: designed via
the Sommerfeld number and minimum film thickness so metal never touches metal.

**Next:** the gears that connect shafts.
