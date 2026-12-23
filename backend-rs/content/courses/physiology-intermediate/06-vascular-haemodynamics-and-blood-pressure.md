
# Vascular haemodynamics and blood pressure

Blood flow through the circulation obeys an Ohm's-law analogue: flow equals
pressure difference over resistance, $Q=\Delta P/R$. Across the whole
circulation, **mean arterial pressure** drives flow against **total peripheral
resistance**:

$$MAP \approx CO \times TPR$$

Resistance is dominated by vessel **radius** through **Poiseuille's law**,
$R\propto 1/r^4$ — so small changes in arteriolar diameter produce large changes
in resistance, making arterioles the chief **resistance vessels**. MAP is
estimated clinically as $DBP + \tfrac{1}{3}(SBP-DBP)$.

Blood pressure is regulated fast by the **baroreceptor reflex** (carotid sinus
and aortic arch → medulla → autonomic outflow) and slowly by the kidneys and the
**renin–angiotensin–aldosterone system**. Veins, the **capacitance vessels**,
hold most of the blood volume.

```mermaid
flowchart LR
  BP[Arterial pressure] --> Baro[Baroreceptors]
  Baro --> Med[Medullary centre]
  Med --> ANS[Autonomic outflow]
  ANS --> HRT[HR, contractility, TPR]
  HRT --> BP
```

```plot
{"title": "Poiseuille: resistance vs vessel radius", "xLabel": "vessel radius (relative)", "yLabel": "resistance (relative)", "xRange": [0.5,3], "yRange": [0,16], "grid": true, "functions": [{"expr": "1/x^4", "label": "R ~ 1/r^4", "color": "#dc2626"}]}
```

**Next:** the kidney, filtration and clearance.
