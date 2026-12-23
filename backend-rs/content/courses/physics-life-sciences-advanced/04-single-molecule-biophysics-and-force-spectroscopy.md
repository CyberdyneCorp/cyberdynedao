
# Single-molecule biophysics and force spectroscopy

Bulk experiments report averages; single-molecule methods reveal the **rare
states and stochastic dynamics** hidden underneath. **Optical and magnetic
tweezers** and the **AFM** apply piconewton forces to a single DNA strand,
protein or motor, while reading nanometre displacements — enough to watch a
kinesin step 8 nm along a microtubule, ATP by ATP.

Pulling on a folded molecule biases its energy landscape. Bell's model predicts
that an applied force $F$ lowers an unfolding barrier, so the off-rate grows
exponentially, $k(F) = k_0\,e^{F x^\ddagger / k_B T}$, where $x^\ddagger$ is the
distance to the transition state. Force spectroscopy thus maps the **energy
landscape** of folding and binding directly.

```plot
{"title": "Bell model: unfolding rate vs applied force", "xLabel": "force (pN)", "yLabel": "off-rate (relative)", "xRange": [0, 10], "yRange": [0, 20], "grid": true, "functions": [{"expr": "exp(0.3*x)", "label": "k(F) = k0 e^(F x‡/kT)", "color": "#dc2626"}]}
```

Force is exponentially powerful — modest piconewtons can accelerate unfolding
millionfold.

**Next:** how molecular structures are actually solved.
