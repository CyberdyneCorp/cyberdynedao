# Motion planning & obstacle avoidance

A planned path assumes a **static, known** world. Reality has **moving people, doors,
unexpected obstacles**, and a robot that **can't turn on a dime**. **Motion planning
and obstacle avoidance** bridge the gap: they turn a geometric path into safe,
**executable** motion, reacting to what the planner didn't know.

The split is **deliberative vs reactive**:

- **Deliberative (global) planning** — the A\*/RRT path over the known map: optimal-ish
  and far-sighted, but **slow** and blind to new obstacles.
- **Reactive (local) avoidance** — fast, sensor-driven steering that **dodges**
  obstacles in real time but is **myopic** (can get stuck). Real systems run a
  **two-layer** architecture: a global planner sets the route; a local planner
  follows it while reacting to immediate obstacles.

**Potential fields** — an elegant reactive idea: treat the goal as an **attractive**
force pulling the robot in, and obstacles as **repulsive** forces pushing it away.
The robot moves down the **gradient** of the summed potential:

$$ U(x) = U_{\text{att}}(x) + U_{\text{rep}}(x), \qquad F = -\nabla U $$

Simple, smooth, and runs in real time. Its famous flaw: **local minima** — the robot
can get **trapped** in a spot where attraction and repulsion cancel (e.g. in a
U-shaped obstacle) and stall, never reaching the goal. Fixes add random escapes,
navigation functions, or fall back to a global planner.

```
  potential field:    goal pulls (↓ low potential)
      obstacle (high potential, repels)
        ╲   ╱
   robot →●→→→→ goal        but a U-shaped trap can create a
        ╱   ╲                   LOCAL MINIMUM where the robot stalls
```

A 1-D slice shows the idea: a **quadratic well** at the goal (here x = 8) plus a
**repulsive spike** at an obstacle (x = 4). Drag the repulsion strength — too weak
and the robot clips the obstacle; too strong and the spike can carve a **local
minimum** the robot stalls in:

```plot
{"title": "Potential field U(x): goal well + obstacle spike — drag repulsion", "xLabel": "position x", "yLabel": "potential U", "xRange": [0, 10], "yRange": [0, 12], "controls": [{"name": "krep", "label": "repulsion strength", "range": [1, 8], "step": 1, "value": 4}], "functions": [{"expr": "0.1 * pow(x - 8, 2) + krep / (pow(x - 4, 2) + 0.3)", "label": "U(x) = U_att + U_rep", "color": "#2563eb"}]}
```

The potential and its gradient (the steering force) in **MATLAB** (for the REPL):

```matlab
x = linspace(0, 10, 200);
katt = 0.1; krep = 4; xgoal = 8; xobs = 4;
U = katt*(x - xgoal).^2 + krep ./ ((x - xobs).^2 + 0.3);
F = -gradient(U, x(2) - x(1));      % force = -dU/dx steers the robot
disp('min potential near x ='); disp(x(U == min(U)))
disp('max repulsive force near the obstacle ='); disp(max(abs(F)))
```

**Dynamic Window Approach (DWA)** — the practical local planner for wheeled robots,
because it respects the robot's **dynamics**. It searches over **achievable (v, ω)
commands** (the "dynamic window" of velocities reachable in the next instant given
acceleration limits), simulates the short arc each would produce, and **scores** each
by an objective that balances:

- **progress toward the goal** (or the global path),
- **clearance from obstacles** (reject any arc that would collide),
- **speed** (prefer faster, smoother motion).

It then executes the best (v, ω) for one step and repeats. DWA naturally produces
**smooth, dynamically feasible** motion and is a staple of ROS navigation. The
**Velocity Obstacle / RVO** family extends reactive avoidance to **moving** obstacles
and **multi-robot** settings (each robot picks velocities that avoid collision cones).

**The key architecture and trade-off:** global planners are **complete and
far-sighted but slow**; local methods are **fast and reactive but myopic** (and can
get stuck in local minima). Layering them — **plan globally, avoid locally** — gives
both safety and goal-reaching, and is how virtually every real autonomous robot
navigates. Whatever the avoidance method, its output is still a **(v, ω) command**,
which a **path-tracking controller** must execute on the real, non-holonomic robot —
next.
