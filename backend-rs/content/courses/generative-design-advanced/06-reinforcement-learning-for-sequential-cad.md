
# Reinforcement learning for sequential CAD

A CAD model is built as a *sequence* of operations — sketch, extrude, fillet,
pattern. This makes design a **sequential decision problem**, and **reinforcement
learning (RL)** a natural fit. An **agent** observes the current geometry (state
$s_t$), picks an operation (action $a_t$), and receives a **reward** $r_t$ tied to
performance (stiffness gained per gram added, constraint satisfaction).

The agent learns a **policy** $\pi_\theta(a\mid s)$ maximizing expected discounted
return

$$J(\theta) = \mathbb{E}_{\pi_\theta}\!\left[\sum_{t=0}^{T}\gamma^{t} r_t\right],
\qquad 0 < \gamma < 1.$$

RL has driven generative CAD command sequences, layout and packing, and process
planning. With training (episodes), average return climbs toward the achievable
optimum:

```plot
{"title": "Average episode return vs training episodes", "xLabel": "training episodes (thousands)", "yLabel": "return (relative, higher better)", "xRange": [0, 30], "yRange": [0, 1.1], "grid": true, "functions": [{"expr": "1 - exp(-0.15*x)", "label": "learning curve", "color": "#16a34a"}]}
```

```python
import numpy as np

# One REINFORCE policy-gradient step over a CAD-operation episode
def discounted_returns(rewards, gamma=0.95):
    g, out = 0.0, []
    for r in reversed(rewards):              # accumulate backward
        g = r + gamma * g
        out.append(g)
    return np.array(out[::-1])

rewards = [0.0, 0.2, 0.0, 0.5, 1.0]         # reward per CAD action in the episode
G = discounted_returns(rewards)
G = (G - G.mean()) / (G.std() + 1e-8)        # baseline-subtracted advantage
print("normalized returns:", G.round(3))     # weights the log-prob gradient
```

```mermaid
flowchart LR
  STATE["State - current geometry"] --> POLICY["Policy pi_theta(a|s)"]
  POLICY --> ACT["CAD action - extrude / fillet / ..."]
  ACT --> ENV["Apply + simulate"]
  ENV --> REW["Reward - performance gain"]
  REW -->|"policy gradient update"| POLICY
  ENV --> STATE
```

**Next:** language and multimodal models as CAD copilots.
