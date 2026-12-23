# Path planning: Dijkstra, A*, RRT, PRM

With a map, the robot must **find a path** from start to goal — ideally short, and
**collision-free**. Path planners split into two great families: **graph search**
(great for grids / discrete maps) and **sampling-based** (great for
high-dimensional / continuous spaces).

**Graph search** treats the map as a graph (e.g. occupancy-grid cells = nodes,
adjacency = edges):

- **Dijkstra's algorithm** — expands outward from the start in order of **cost-so-far
  $g(n)$**, guaranteeing the **shortest** path. Correct but **uninformed**: it
  explores in all directions equally, so it's slow on large maps.
- **A\*** — Dijkstra **+ a heuristic**. It orders the search by

  $$ f(n) = g(n) + h(n) $$

  where $g(n)$ is cost-so-far and $h(n)$ is an **estimate of the cost-to-go** to the
  goal (e.g. straight-line/Euclidean or Manhattan distance). The heuristic
  **guides** the search toward the goal, exploring far fewer nodes. If $h$ is
  **admissible** (never overestimates the true cost), A\* is **optimal**; the closer
  $h$ is to the truth, the faster it runs (h = 0 reduces A\* to Dijkstra). The
  default grid planner.

```
   Dijkstra: explores a circle      A*: heuristic pulls toward goal
       · · · · ·                        · ·
     · · S · · ·                      S · · ·
     · · · · · G   (wasteful)           · · · G   (focused)
       · · · · ·                          ·
```

**Sampling-based planners** avoid building a full grid — essential when the space is
**high-dimensional** (a robot arm, or (x, y, θ) with kinematic constraints) where a
grid would be astronomically large:

- **RRT (Rapidly-exploring Random Tree)** — grow a tree from the start: repeatedly
  **sample a random point**, find the **nearest** tree node, and **extend** a small
  step toward the sample (if collision-free). The tree rapidly fans into free space
  and finds *a* path fast. **Probabilistically complete** (finds a solution if one
  exists, given time) but the path is **not optimal** (jagged).
- **RRT\*** — the optimal variant: it **rewires** the tree as it grows, so the path
  **converges to the optimal** as samples increase. The standard for high-DOF
  planning.
- **PRM (Probabilistic Roadmap)** — sample many random free configurations, connect
  nearby ones into a **roadmap graph** once, then answer **many** start→goal queries
  by graph search. Great for **multi-query** planning in a static map.

**How to choose:**

```
  low-dim grid / known map, want optimal   -> A* (or Dijkstra)
  high-dim / kinodynamic, want fast feasible-> RRT
  high-dim, want optimal                    -> RRT*
  static map, many queries                  -> PRM
```

A\*'s priority is $f(n) = g(n) + h(n)$. Walking *toward* the goal, cost-so-far $g$
**rises** while the heuristic estimate-to-go $h$ **falls** — their sum $f$ stays near
the (constant) true path cost for nodes on the optimal path, which is exactly why A\*
barely strays from it. Drag the total path length D to see how the two terms trade
off along the route:

```plot
{"title": "A* priority f = g + h along the optimal path — drag total length D", "xLabel": "distance travelled from start", "yLabel": "cost", "xRange": [0, 10], "yRange": [0, 12], "controls": [{"name": "D", "label": "total path length D", "range": [4, 10], "step": 1, "value": 8}], "functions": [{"expr": "x", "label": "g (cost-so-far)", "color": "#16a34a"}, {"expr": "D - x", "label": "h (estimate-to-go)", "color": "#dc2626"}, {"expr": "D", "label": "f = g + h (≈ const)", "color": "#2563eb"}]}
```

Two cross-cutting truths: planners search a **configuration space** where obstacles
are **inflated by the robot's radius** (so a point-robot search stays collision-free),
and the output is a **geometric path** — a sequence of waypoints — that still has to
be **driven** by a controller that respects the robot's kinematics. Next we make A\*
concrete, then add reactive obstacle avoidance and path tracking.
