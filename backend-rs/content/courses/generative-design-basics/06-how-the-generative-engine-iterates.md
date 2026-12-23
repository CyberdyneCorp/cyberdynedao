
# How the generative engine iterates

Under the hood, the engine runs a loop. It proposes a material distribution,
simulates it with **finite element analysis (FEA)** to get stress and
displacement, scores it against the objectives and constraints, then nudges the
distribution toward better designs — and repeats until the result stops improving
(**convergence**).

```mermaid
flowchart LR
  INIT["Initial material field"] --> FEA["FEA solve - stress, displacement"]
  FEA --> SCORE["Score objectives + constraints"]
  SCORE --> UPD["Update material field"]
  UPD --> CONV{"Converged?"}
  CONV -->|"no"| FEA
  CONV -->|"yes"| OUT["Candidate geometry"]
```

Each loop is one full simulate-and-update step, and most engines report the
objective every iteration. A healthy run shows the objective falling quickly at
first and then flattening as it approaches the optimum:

```plot
{"title": "Objective vs iteration in a generative run", "xLabel": "iteration", "yLabel": "objective (relative, lower better)", "xRange": [0, 30], "yRange": [0, 1.1], "grid": true, "functions": [{"expr": "exp(-0.18*x)", "label": "objective convergence", "color": "#dc2626"}]}
```

You can watch convergence numerically with a simple stopping rule: stop when the
relative change in the objective drops below a tolerance.

```python
def converged(history, tol=1e-3):
    # True once the objective stops improving by more than tol (relative)
    if len(history) < 2:
        return False
    prev, curr = history[-2], history[-1]
    return abs(prev - curr) / (abs(prev) + 1e-12) < tol

obj = [1.0, 0.62, 0.41, 0.33, 0.305, 0.3041]
for k in range(2, len(obj) + 1):
    if converged(obj[:k]):
        print("converged at iteration", k - 1)   # converged at iteration 5
        break
```

More iterations and a finer mesh give a better answer but cost compute, so the
engineer sets a budget and a tolerance up front.

**Next:** the manufacturing constraints that keep candidates buildable.
