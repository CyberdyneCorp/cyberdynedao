
# The digital PID loop

**PID** is the workhorse feedback law. From the error $e=r-y$ (reference minus measurement) it forms
$$u(t)=K_p\,e+K_i\!\int e\,dt+K_d\frac{de}{dt}.$$
**P** reacts to present error, **I** removes steady-state offset by accumulating past error, **D** anticipates by reacting to the trend (and adds damping).

On an MCU it runs in **discrete time** at period $T_s$. The simplest realisation integrates by sum and differentiates by backward difference:
$$u_k = K_p e_k + K_i T_s\!\sum_{j\le k} e_j + \frac{K_d}{T_s}(e_k-e_{k-1}).$$

```plot
{"title": "Closed-loop step: under-, critically and over-damped", "xLabel": "t (s)", "yLabel": "output", "xRange": [0,10], "yRange": [0,1.5], "grid": true, "functions": [{"expr": "1 - exp(-0.5*x)*cos(1.5*x)", "label": "under-damped", "color": "#dc2626"}, {"expr": "1 - exp(-1.2*x)*(1+1.2*x)", "label": "well damped", "color": "#16a34a"}]}
```

```python
class PID:
    def __init__(self, kp, ki, kd, Ts, umin=-1e9, umax=1e9):
        self.kp,self.ki,self.kd,self.Ts = kp,ki,kd,Ts
        self.umin,self.umax = umin,umax
        self.integ = 0.0; self.prev = 0.0
    def step(self, r, y):
        e = r - y
        self.integ += e*self.Ts
        d = (e - self.prev)/self.Ts
        u = self.kp*e + self.ki*self.integ + self.kd*d
        u = max(self.umin, min(self.umax, u))   # saturate
        # anti-windup: don't keep integrating once saturated
        if u in (self.umin, self.umax):
            self.integ -= e*self.Ts
        self.prev = e
        return u
```

Two practical must-haves: **integrator anti-windup** (above) and **derivative filtering** to tame measurement noise.

**Next:** check what you have learned.
