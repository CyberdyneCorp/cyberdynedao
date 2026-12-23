
# Forced convection correlations

With $Re$ and $Pr$ in hand, standard correlations give $Nu$. A few you will use
constantly:

**Flat plate, laminar, average:** $\overline{Nu}_L = 0.664\,Re_L^{1/2}Pr^{1/3}$
(valid $Re_L < 5\times10^5$, $Pr \gtrsim 0.6$).

**Internal pipe flow, turbulent (Dittus-Boelter):**
$$Nu_D = 0.023\,Re_D^{0.8}Pr^{n},$$
with $n = 0.4$ for heating the fluid and $n = 0.3$ for cooling it, valid for
$Re_D \gtrsim 10\,000$ and fully developed flow. $L$ here is the pipe diameter
$D$, and $h = Nu_D\,k/D$.

**Cylinder in cross-flow (Hilpert/Churchill-Bernstein)** and **sphere** have
their own forms. Always evaluate fluid properties at an appropriate mean
temperature (film temperature for external flow, bulk mean for internal).

```plot
{"title": "Dittus-Boelter: Nu vs Reynolds number (Pr=4, log-log feel)", "xLabel": "Re (10^4 units)", "yLabel": "Nu", "xRange": [1, 20], "yRange": [0, 400], "grid": true, "functions": [{"expr": "0.023*(10000*x)^0.8*4^0.4", "label": "Nu = 0.023 Re^0.8 Pr^0.4", "color": "#2563eb"}]}
```

```python
def dittus_boelter(Re, Pr, heating=True):
    n = 0.4 if heating else 0.3
    return 0.023 * Re**0.8 * Pr**n

Re, Pr, D, k = 5e4, 4.0, 0.025, 0.6   # water in a 25 mm tube
Nu = dittus_boelter(Re, Pr, heating=True)
h = Nu * k / D
print(f"Nu = {Nu:.1f}, h = {h:.0f} W/m2K")
```

**Next:** natural convection and the Rayleigh number.
