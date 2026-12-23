
# First-order differential equations

A **differential equation** specifies the *rate* of change of a quantity rather
than the quantity itself, and is the natural language of dynamic biology. The
simplest, $\frac{dN}{dt} = r N$, says the growth rate is proportional to the
current size; its solution is exponential, $N(t) = N_0 e^{r t}$.

A more realistic model adds a ceiling. The **logistic equation**
$$\frac{dN}{dt} = r N \left(1 - \frac{N}{K}\right)$$
introduces a **carrying capacity** $K$: growth is near-exponential when $N$ is
small but slows to zero as $N \to K$. Its solution is the S-shaped logistic
curve, widely used for resource-limited population and tumour growth.

A first-order decay model, $\frac{dC}{dt} = -k C$, gives $C(t) = C_0 e^{-k t}$
and is the foundation of single-compartment **pharmacokinetics**. The general
skill is reading a model's qualitative behaviour from its equation: where
$\frac{dN}{dt} = 0$ are the **steady states**, and the sign of the rate either
side tells you whether they are stable.

```plot
{"title": "Logistic growth toward carrying capacity K=10", "xLabel": "time", "yLabel": "population N", "xRange": [0, 12], "yRange": [0, 11], "grid": true, "functions": [{"expr": "10/(1+9*exp(-0.8*x))", "label": "N(t), logistic with K = 10", "color": "#dc2626"}]}
```

**Next:** a quiz on the intermediate toolkit.
