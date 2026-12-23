
# Diffusion and random walks

Diffusion is the macroscopic face of molecular random walks. **Fick's first law**
relates flux to a concentration gradient, $J = -D\,\dfrac{dC}{dx}$, and combined
with conservation gives **Fick's second law**, the diffusion equation
$$\frac{\partial C}{\partial t} = D\,\frac{\partial^2 C}{\partial x^2}.$$

The key result is that mean-square displacement grows **linearly with time**:
$\langle x^2 \rangle = 2Dt$ in one dimension. So the time to diffuse a distance
$L$ scales as $L^2/D$ — fine for a micron-sized cell (milliseconds) but hopeless
across a metre, which is why large organisms need circulatory and respiratory
**bulk transport**, not diffusion alone.

The diffusion coefficient itself follows the **Stokes-Einstein** relation
$D = k_B T / 6\pi\eta r$: smaller molecules in less viscous fluid diffuse faster.

```plot
{"title": "Diffusion spreading: width vs time", "xLabel": "time (relative)", "yLabel": "RMS displacement", "xRange": [0, 10], "yRange": [0, 5], "grid": true, "functions": [{"expr": "sqrt(2*x)", "label": "sqrt(2 D t)", "color": "#16a34a"}]}
```

The square-root growth is the signature of a random walk — and the reason
diffusion is slow over long distances.

**Next:** moving solutes across membranes.
