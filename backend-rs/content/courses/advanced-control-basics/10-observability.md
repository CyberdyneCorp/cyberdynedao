# Observability

Controllability asks whether the input can *reach* every state; **observability**
asks the dual question — whether watching the output long enough lets us
*reconstruct* the full internal state. A system is **observable** if the initial
state $\mathbf{x}(0)$ can be determined from the output $\mathbf{y}(t)$ over a
finite interval (with the known input).

**The test.** Build the **observability matrix**

$$\mathcal{O} = \begin{bmatrix} C \\ CA \\ CA^2 \\ \vdots \\ CA^{n-1} \end{bmatrix}.$$

The system is observable **iff** $\operatorname{rank}(\mathcal{O}) = n$.

This is the mathematical **dual** of controllability: $(A, C)$ is observable
exactly when $(A^\top, C^\top)$ is controllable. So every controllability result
has an observability twin — including the design tools to come.

```mermaid
flowchart LR
  Y[measured output y t] --> OBS["observer / estimator"]
  U[known input u t] --> OBS
  OBS --> XH["state estimate x-hat"]
```

If a system is **unobservable**, some internal mode never shows up in the output;
we are blind to it. The fix in practice is either to add a sensor (change $C$) or,
when that mode is stable and we only need its decay, to accept the loss.

Together, controllability and observability are the structural conditions behind
the two pillars of state-space design:

- **Controllable** ⟹ we can place poles with **state feedback**.
- **Observable** ⟹ we can build a **state observer** to estimate the states we
  cannot measure.

The Intermediate course combines both into the controller + observer design.

**Next:** check what you've learned.
