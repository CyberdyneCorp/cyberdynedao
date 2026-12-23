# Survival analysis and time-to-event endpoints

Many trials measure **time to an event** — death, relapse, progression. Such
data need special methods because some patients are **censored**: they leave the
study or reach its end without the event, so we know only that their event time
*exceeds* their observed time.

The **survival function** $S(t) = P(T > t)$ is the probability of remaining
event-free past time $t$. It is estimated nonparametrically by the
**Kaplan–Meier** curve, a step function that drops at each observed event.

```plot
{"title": "Survival function S(t)", "xLabel": "time", "yLabel": "S(t) = P(T > t)", "xRange": [0,10], "yRange": [0,1.05], "grid": true, "functions": [{"expr": "exp(-0.3*x)", "label": "exponential survival", "color": "#2563eb"}]}
```

Two arms' curves are compared with the **log-rank test**. To quantify the
effect, the **Cox proportional-hazards model** estimates the **hazard ratio**
$HR$: the relative instantaneous event rate in treatment versus control. An
$HR < 1$ means the treatment lowers risk; $HR = 0.7$ is a 30% reduction in the
hazard at any moment, *assuming* the ratio is constant over time (the
**proportional-hazards** assumption, which should be checked).

```mermaid
flowchart LR
  D[Time-to-event data] --> KM[Kaplan-Meier estimate]
  KM --> LR[Log-rank test]
  D --> COX[Cox model]
  COX --> HR[Hazard ratio + CI]
```

**Next:** the quality systems that make trial data trustworthy.
