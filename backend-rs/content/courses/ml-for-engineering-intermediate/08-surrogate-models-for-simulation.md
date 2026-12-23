
# Surrogate models for simulation

A high-fidelity CFD or FEA run can take hours. A **surrogate** (metamodel) learns
the simulator's input-output map from a modest set of runs, then answers new
queries in milliseconds — enabling design exploration, optimization and
uncertainty quantification that would otherwise be infeasible. The recipe:
sample the design space well (e.g. **Latin hypercube sampling**), run the
expensive model at those points, fit a surrogate (polynomial, GP, or NN), and
validate.

```mermaid
flowchart LR
  D["Design of experiments (LHS)"] --> S["Run expensive simulator"]
  S --> F["Fit surrogate model"]
  F --> V{"Accurate enough?"}
  V -->|no| A["Add samples (adaptive)"]
  A --> S
  V -->|yes| U["Optimize / explore in ms"]
```

Surrogate accuracy improves as more training samples are added, with diminishing
returns:

```plot
{"title": "Surrogate error vs number of simulation samples", "xLabel": "samples", "yLabel": "relative error", "xRange": [5, 50], "yRange": [0, 0.5], "grid": true, "functions": [{"expr": "2/x", "label": "error ~ 1/n", "color": "#dc2626"}]}
```

```matlab
% Latin hypercube design + GP surrogate (MATLAB)
X = lhsdesign(30, 3);                 % 30 samples in 3D unit cube
Y = arrayfun(@(i) expensive_sim(X(i,:)), 1:30)';
gpr = fitrgp(X, Y, 'KernelFunction', 'ardsquaredexponential');
yhat = predict(gpr, Xnew);            % instant evaluation
```

**Next:** check your understanding of intermediate methods.
