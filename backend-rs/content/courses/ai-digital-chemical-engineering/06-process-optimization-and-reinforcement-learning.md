# Process optimization and reinforcement learning

A model that predicts is useful; a model that **decides** is
transformative. **Optimization** finds the operating point that maximizes
an objective (yield, profit, energy efficiency) subject to constraints
(safety limits, purity specs, equipment capacity).

The classic layered scheme in a plant:

- **RTO** - real-time optimization sets the best steady-state targets
  (setpoints) from a rigorous economic model, minutes to hours.
- **APC / MPC** - model predictive control drives the process to those
  setpoints, respecting constraints, seconds to minutes.
- **Regulatory control** - PID loops act instant to instant.

A general nonlinear program for an operating point:

```text
maximize    profit(x)  =  revenue(products) - cost(feed, energy)
subject to  g(x) <= 0    safety and quality constraints
            h(x)  = 0    mass and energy balances
            xL <= x <= xU   valve, flow and temperature bounds
```

**Machine learning** enters in two ways. A trained model can be the fast
**surrogate** that replaces a slow rigorous simulation inside the
optimizer (thousands of evaluations become milliseconds). And
**reinforcement learning (RL)** learns a control **policy** by trial and
error against a simulator: an **agent** observes the process **state**,
takes an **action** (adjust setpoints), and receives a **reward** (profit
minus constraint penalties), improving over many episodes.

```python
# reward shaping for an RL controller of a distillation column
def reward(state, action, next_state):
    profit = value(next_state["distillate"]) - energy_cost(action["reboiler_Q"])
    penalty = 0.0
    if next_state["impurity_ppm"] > 50:      # off-spec product
        penalty += 100.0
    if next_state["flooding_margin"] < 0:    # unsafe hydraulics
        penalty += 500.0
    return profit - penalty
```

RL is powerful but demanding: it needs a **faithful simulator** (you do
not explore on the real plant), careful reward design, and guardrails so
the learned policy never proposes an unsafe action. In practice RL and MPC
increasingly blend - RL for hard nonlinear or economic trade-offs, MPC's
constraint handling for safety.

```mermaid
graph TD
    RTO["RTO economic setpoints"] --> MPC["MPC drives to setpoints"]
    MPC --> PID["PID regulatory loops"]
    PID --> PLANT["Plant"]
    PLANT --> STATE["State measurements"]
    STATE --> AGENT["RL agent"]
    AGENT --> REWARD["Reward profit minus penalties"]
    REWARD --> AGENT
```

Remember: prediction tells you what will happen; optimization and RL
decide what to do about it - always inside hard safety constraints.
