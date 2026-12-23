# The localization problem & belief

**Localization** is the question that defines mobile robotics: *given a map, noisy
sensors, and noisy motion, where am I?* Odometry alone drifts without bound (last
course); localization fights that drift by **fusing motion with observations of the
world** — and it does so in the language of **probability**, because every
measurement and every move is uncertain.

**The key shift in mindset: track a *belief*, not a point.** Instead of claiming
"the robot is at exactly x", we maintain a **probability distribution over all
possible poses** — the **belief** $bel(x)$. A sharp, peaked belief means "I'm
confident"; a flat, spread-out belief means "I'm lost." This is honest: the robot
*knows what it doesn't know*, and acts accordingly.

```
  lost (flat belief)             confident (peaked belief)
  prob │▁▁▂▂▂▂▂▂▁▁              prob │      ▁██▁
       └───────────  pose            └──────────────  pose
   could be anywhere                  almost certainly here
```

Three flavours of the problem, in increasing difficulty:

- **Position tracking** — you know roughly where you start; just keep the (single,
  peaked) belief updated as you move. The easy, common case.
- **Global localization** — you have **no idea** where you start (the
  *wake-up / kidnapped robot* problem); the belief starts flat over the whole map
  and must **converge** to the truth from scratch. Much harder — needs a
  representation that can hold *many* hypotheses at once.
- **Failure recovery** — detect that you've become lost (belief went wrong) and
  re-localize. Robustness matters in the real world.

**Two streams of information** drive the belief, and they push it in opposite
directions:

- **Motion (control u)** — the robot moves; this **shifts** the belief and, because
  motion is noisy, **spreads it out** (uncertainty grows). The *prediction*.
- **Measurements (observation z)** — the robot senses; this **sharpens** the belief
  toward poses consistent with what it saw (uncertainty shrinks). The *correction*.

Localization is the perpetual tug-of-war between these two: **moving blurs the
belief, sensing focuses it.** The whole course is about doing this fusion
*recursively* and *optimally*. The mathematical engine that combines motion and
measurement to update a belief is the **Bayes filter** — the foundation of every
method that follows (histogram, Kalman/EKF, particle filter). Next.
