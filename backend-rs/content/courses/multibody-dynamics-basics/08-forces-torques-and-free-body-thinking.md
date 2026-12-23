
# Forces, torques and free-body thinking

Motion comes from **applied loads**: gravity, springs and dampers, motor/actuator torques, contact and friction. In a multibody model these are added on top of the joint reactions, which are *unknowns* the simulation solves for. The bookkeeping tool is still the **free-body diagram (FBD)** — but now one per body, with joint reactions appearing as equal-and-opposite pairs (Newton's third law) between connected bodies.

A spring of stiffness $k$ between two attachment points contributes a force $F=-k(\ell-\ell_0)$ along its line of action; a linear damper adds $-c\dot\ell$. These translate into forces and moments on each connected body and are the easiest way to add compliance to an otherwise rigid model.

Cutting a joint and exposing its reaction is exactly how we will later assemble the equations of motion: each body gets $\sum\mathbf F=m\mathbf a_G$ and $\sum M_G=I_G\alpha$, and the joint reactions couple them.

```mermaid
flowchart LR
  A[Isolate each body] --> B[Draw applied loads: gravity, springs, motors]
  B --> C[Expose joint reactions as 3rd-law pairs]
  C --> D[Write F = m a and M = I alpha per body]
  D --> E[Couple via shared reactions]
```

```plot
{"title": "Spring force vs stretch (k = 800 N/m)", "xLabel": "stretch l - l0 (m)", "yLabel": "spring force (N)", "xRange": [-0.1,0.1], "yRange": [-80,80], "grid": true, "functions": [{"expr": "-800*x", "label": "F = -k (l - l0)", "color": "#16a34a"}]}
```

**Next:** what a solver does with all of this.
