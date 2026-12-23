
# Reinforcement learning for property optimization

Likelihood training reproduces the data; **reinforcement learning (RL)** pushes
a generator toward molecules with *better* properties than the data. The
generator is a **policy** $\pi_\theta$ that builds a molecule as a sequence of
actions (tokens or graph edits); a **reward** $R$ scores the finished molecule
(e.g. predicted potency, QED, docking score).

The **REINFORCE** policy-gradient update maximizes expected reward:

$$\nabla_\theta J(\theta) = \mathbb{E}_{x\sim\pi_\theta}\big[(R(x) - b)\,\nabla_\theta \log \pi_\theta(x)\big],$$

where the baseline $b$ reduces variance. The influential **REINVENT** approach
adds a KL-style penalty to a fixed **prior** policy so the agent earns reward
*without drifting into invalid or bizarre chemistry*:

$$R_{aug} = R(x) - \lambda\, [\log \pi_\theta(x) - \log \pi_{prior}(x)].$$

```mermaid
flowchart LR
  PRIOR["Pretrained prior policy"] --> AGENT["Agent policy pi_theta"]
  AGENT --> MOL["Sampled molecule"]
  MOL --> SCORE["Reward R(x): activity, QED, docking"]
  SCORE -->|policy gradient| AGENT
  PRIOR -.KL penalty.-> AGENT
```

A central danger is **reward hacking**: the agent exploits flaws in the scoring
function (e.g. a QSAR model's blind spot) to score high while being useless.
Mitigations include multi-objective rewards, diversity bonuses and
experience replay. Average reward typically climbs and saturates as the policy
specializes.

```plot
{"title": "Average reward during RL fine-tuning", "xLabel": "training steps", "yLabel": "mean reward", "xRange": [0, 10], "yRange": [0, 1.1], "grid": true, "functions": [{"expr": "1/(1+exp(-(x-4)))", "label": "mean reward", "color": "#16a34a"}]}
```

**Next:** searching latent spaces with Bayesian optimization.
