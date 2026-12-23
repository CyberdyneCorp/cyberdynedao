# Multiple solutions, reach & singularities

Unlike FK, IK is rarely unique:

- **Multiple solutions.** $\theta_2$ from $\arccos$ can be $\pm$ — the famous **elbow-up vs elbow-down** poses reach the *same* point. A 6-DOF arm typically has up to **8** IK solutions; the controller picks one (joint limits, obstacle avoidance, staying away from singularities).
- **No solution.** If the target is outside the workspace annulus, $|\cos\theta_2| > 1$ and $\arccos$ is undefined — the point is simply unreachable.
- **Singularities.** At the workspace boundary (arm fully stretched, $\theta_2 = 0$) the two solutions merge and the arm **loses a degree of freedom** — it can't move radially. Near there, small Cartesian moves demand huge joint speeds.

These are exactly why path planning keeps the arm *inside* its dexterous region. The Jacobian (next) makes the singularity idea precise.

**Next:** velocities and the Jacobian.