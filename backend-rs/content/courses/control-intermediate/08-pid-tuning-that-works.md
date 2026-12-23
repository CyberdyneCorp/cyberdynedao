# PID tuning that works

Theory gets you close; these practices get you a loop that survives the real
world.

## A repeatable starting point: Ziegler-Nichols

1. Set $K_i = K_d = 0$. Raise $K_p$ until the output **oscillates steadily** -
   that's the **ultimate gain** $K_u$ and **period** $T_u$.
2. Back off and set, for a PID:
   $K_p = 0.6 K_u$, $K_i = 1.2 K_u / T_u$, $K_d = 0.075 K_u T_u$.

Z-N is aggressive (~25% overshoot) - a *starting point*, not a final answer.
Many shops prefer gentler rules (Tyreus-Luyben) or just manual tuning.

## Manual tuning, the way practitioners do it

| Symptom | Fix |
|---------|-----|
| Too slow | raise $K_p$ |
| Steady-state offset | add / raise $K_i$ |
| Overshoot / ringing | add (filtered) $K_d$, or lower $K_p$ |
| Noisy, jittery actuator | lower $K_d$ or filter it harder |
| Big overshoot after saturation | add **anti-windup** |

## The two fixes that separate textbook PID from working PID

- **Anti-windup.** When the actuator **saturates** (a valve is 100% open), the
  integral keeps accumulating error it can't act on, then overshoots massively
  when it recovers. Clamp or back-calculate the integral while saturated.
- **Derivative filtering & setpoint weighting.** Pure D amplifies noise and
  "kicks" on setpoint steps. Filter D with a first-order lag, and apply D to the
  *measurement* (not the error) to avoid derivative kick.

```matlab
C = pid(Kp, Ki, Kd, Tf);    % Tf = derivative filter time constant
% Simulink blocks add clamping anti-windup directly.
```

```python
# In the discrete loop: clamp u, and only integrate when not saturated.
# if u > umax: u = umax; integral -= e*dt   # simple back-off anti-windup
```

> **Practical insight:** discretize deliberately. Sample fast (10-20x your
> bandwidth), and remember every line of controller code adds delay - which
> eats the phase margin you fought for.

**Next:** tune a PID on a real second-order plant, with anti-windup.
