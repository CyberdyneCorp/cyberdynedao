# Coordination & discrimination

When relays in series both see the same downstream fault, only the one
**closest** to the fault should trip — that is **discrimination** (selectivity).
We achieve it by **grading**.

- **Time grading.** Each relay upstream is set with a longer delay than the one
  downstream, separated by a **coordination time interval (CTI)** of about
  **0.3 s**. The downstream relay always operates first; the upstream relay waits
  out the CTI as backup.
- **Current grading.** Because fault current falls with distance, an upstream
  relay can be set to pick up only at the *higher* current of a near fault,
  ignoring the smaller current of a far one.
- **Combined (inverse-time) grading.** Inverse curves naturally give both — at
  high current the downstream relay is much faster, and the curves are stacked a
  CTI apart.

The two curves below are a downstream relay (R1, faster) and its upstream backup
(R2). At every current R2 stays **above** R1 by the coordination margin, so R1
always clears first:

```plot
{"title": "Coordinated relay pair: backup R2 stays a CTI above primary R1", "xLabel": "current (multiples of pickup)", "yLabel": "trip time (s)", "xRange": [1.3, 12], "yRange": [0, 9], "functions": [{"expr": "2/(x^1 - 1)", "label": "R1 primary (downstream)", "color": "#2563eb"}, {"expr": "2/(x^1 - 1) + 0.3 + 2/x", "label": "R2 backup (upstream)", "color": "#dc2626"}]}
```

Coordination studies march from the **furthest-out** relay back toward the
source, stacking each relay a CTI above the last. Too small a margin risks the
backup tripping unnecessarily; too large a margin leaves faults on too long.

**Next:** making overcurrent relays *directional*.
