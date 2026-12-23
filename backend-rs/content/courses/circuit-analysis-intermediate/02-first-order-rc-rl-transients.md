\
# First-order RC/RL transients

A single capacitor (or inductor) with resistance gives a **first-order** circuit
whose response is a single decaying exponential set by the **time constant**
$\tau$.

- **RC circuit:** $\tau = RC$.
- **RL circuit:** $\tau = L/R$.

```mermaid
flowchart LR
  SW["Switch closes (t = 0)"] --> SRC["DC source Vs"]
  SRC -->|"charges through R"| CAP["Capacitor C: v rises to Vs as 1 - e^(-t/RC)"]
  CAP -->|"source removed"| DIS["Discharge: v decays as e^(-t/RC)"]
```

**Step response.** Switch a DC source $V_s$ onto an initially uncharged RC
circuit. The capacitor voltage rises exponentially toward $V_s$:

$$v_C(t) = V_s\left(1 - e^{-t/\tau}\right).$$

After one $\tau$ it reaches $\approx 63\%$ of the final value; after about
$5\tau$ it is essentially settled ($>99\%$). Here $V_s = 1$, $\tau = 1\,\text{s}$
— the red marker is the one-time-constant point:

```plot
{"title": "RC step response: charging toward Vs (τ = 1 s)", "xLabel": "t (s)", "yLabel": "v_C(t) (V)", "xRange": [0, 5], "yRange": [0, 1.2], "functions": [{"expr": "1 - exp(-x)", "label": "v_C(t) = Vs(1 − e^{−t/τ})", "color": "#2563eb"}], "points": [{"x": 1, "y": 0.632, "label": "1τ → 63%", "color": "#dc2626", "size": 7}]}
```

**Natural (discharge) response.** With the source removed, a charged capacitor
decays: $v_C(t) = V_0\,e^{-t/\tau}$. The general first-order solution combines
both:

$$x(t) = x(\infty) + \big(x(0) - x(\infty)\big)\,e^{-t/\tau}.$$

The time constant sets the speed of every relay debounce, RC filter and logic
edge. Smaller $\tau$ = faster response (at the cost of bandwidth/noise).

**Next:** add a second storage element — RLC and damping.
