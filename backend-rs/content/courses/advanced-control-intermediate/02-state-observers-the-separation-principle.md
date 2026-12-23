# State observers & the separation principle

When we cannot measure all of $\mathbf{x}$, we **estimate** it. A
**Luenberger observer** runs a copy of the model and corrects it using the
mismatch between the real and predicted outputs:

$$\dot{\hat{\mathbf{x}}} = A\hat{\mathbf{x}} + B\mathbf{u}
  + L\,(\mathbf{y} - C\hat{\mathbf{x}}).$$

The estimation error $\mathbf{e} = \mathbf{x} - \hat{\mathbf{x}}$ then obeys

$$\dot{\mathbf{e}} = (A - LC)\,\mathbf{e}.$$

So if $(A, C)$ is **observable**, we choose $L$ to place the eigenvalues of
$A - LC$ in the left half-plane and the estimate converges to the truth — exactly
the **dual** of pole placement (place poles of $A - LC$ instead of $A - BK$).

```mermaid
flowchart LR
  R[r] --> SUM(("+"))
  SUM -- u --> P["plant: x"]
  P -- "y" --> OBS["observer: A,B,L -> x-hat"]
  OBS -- "x-hat" --> K["-K"]
  K --> SUM
  P -- "u (also to observer)" --> OBS
```

We now control using the **estimate**: $\mathbf{u} = -K\hat{\mathbf{x}}$. The
remarkable **separation principle** says the closed-loop eigenvalues of this
combined system are simply the union of the controller poles
(eigenvalues of $A - BK$) and the observer poles (eigenvalues of $A - LC$). They
**do not interact**, so you can design the feedback gain $K$ and the observer gain
$L$ completely independently. Rule of thumb: make the observer **2–5× faster**
than the controller so estimation settles before control acts on it.

**Next:** choosing K optimally instead of by hand — the LQR.
