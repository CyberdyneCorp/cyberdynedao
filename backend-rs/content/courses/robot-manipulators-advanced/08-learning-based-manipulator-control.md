
# Learning-based manipulator control

When the model is uncertain or the task is hard to specify analytically (contact,
deformable objects, vision-in-the-loop grasping), **learning-based** methods
complement model-based control. Three families dominate:

- **Reinforcement learning (RL)** — learn a policy $\pi_\theta(a\mid s)$ that
  maximizes expected reward, often trained in simulation and transferred to
  hardware (**sim-to-real**) with domain randomization.
- **Imitation / behaviour cloning** — learn from human demonstrations; recent
  **diffusion policies** and transformer policies handle multimodal, high-DoF
  manipulation.
- **Learned dynamics / residual control** — a network corrects a nominal
  model-based controller, capturing friction and unmodeled effects.

```mermaid
flowchart LR
    SIM[Sim + domain randomization] --> POL[Policy pi_theta]
    DEMO[Human demos] --> POL
    POL --> ROB[Real robot]
    ROB --> OBS[state, reward] --> UPD[policy update] --> POL
```

```python
import numpy as np

# Sketch: residual policy on top of a model-based controller
def control(state, model_torque, policy):
    s = np.asarray(state)
    residual = policy(s)                 # learned correction (NN forward pass)
    return model_torque + residual       # nominal + learned term

# train policy to minimize task loss; nominal term keeps it safe early on
```

Across training episodes the task reward rises and saturates — the signature
learning curve of a converging policy:

```plot
{"title": "RL return vs training episodes (manipulation policy)", "xLabel": "episodes (k)", "yLabel": "normalized return", "xRange": [0,10], "yRange": [0,1.1], "grid": true, "functions": [{"expr": "1 - exp(-0.5*x)", "label": "learning curve", "color": "#16a34a"}]}
```

The pragmatic state of the art is **hybrid**: a model-based controller guarantees
stability and safety while a learned component handles what the model cannot —
giving the data-efficiency of physics with the flexibility of learning.

**Next:** check your understanding with a short quiz.
