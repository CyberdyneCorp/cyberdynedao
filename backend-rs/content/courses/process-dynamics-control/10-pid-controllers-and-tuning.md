# PID controllers and tuning

The **PID controller** is the workhorse of process control - the large
majority of industrial loops are PID or a subset (PI, P). It combines three
actions on the error `e(t) = SP - PV`:

```text
                          1    /                de(t)
u(t) = Kc * [ e(t)  +  ------ | e(t) dt  +  Td ------- ]
                          Ti   /                  dt

Kc = controller gain        (proportional - reacts to present error)
Ti = integral time          (removes steady-state offset - the past)
Td = derivative time        (anticipates - reacts to the rate, the future)
```

What each term does:

- **Proportional (P)** - output proportional to current error. Strong and
  immediate, but pure P leaves a permanent **offset** (steady-state error).
- **Integral (I)** - accumulates past error and keeps adjusting until the
  error is *zero*. It eliminates offset but adds lag and can **wind up** if
  the valve saturates (use anti-windup).
- **Derivative (D)** - responds to how fast the error is changing, adding
  damping and anticipation. Sensitive to noise, so it is often filtered or
  omitted; many loops run as **PI**.

**Tuning** means choosing Kc, Ti, Td for a good balance of speed and
stability. A classic starting point is **Ziegler-Nichols**, using the FOPDT
model (K, tau, theta) from a step test:

```python
# Ziegler-Nichols (open-loop, FOPDT) PI tuning from a step test
def zn_pi(K, tau, theta):
    Kc = 0.9 * tau / (K * theta)   # controller gain
    Ti = 3.33 * theta              # integral time
    return Kc, Ti

# Example: K = 2.0, tau = 30 s, theta = 5 s
Kc, Ti = zn_pi(2.0, 30.0, 5.0)
print(round(Kc, 2), round(Ti, 2))   # -> 2.7  16.65
```

Ziegler-Nichols is aggressive (quarter-amplitude decay); methods like
**IMC / lambda tuning** trade a little speed for robustness and are widely
preferred in practice. Notice the tuning depends directly on the **theta/tau
ratio** - more dead time forces a gentler controller.

```mermaid
graph LR
    E["Error e equals SP minus PV"] --> P["Proportional Kc times e"]
    E --> I["Integral removes offset"]
    E --> D["Derivative adds damping"]
    P --> SUM["Sum to controller output"]
    I --> SUM
    D --> SUM
    SUM --> VALVE["Control valve"]
```

Remember: P reacts to the present, I to the past (kills offset), D to the
future (adds damping); tune Kc, Ti, Td from the process model, and more dead
time means back off the gain.
