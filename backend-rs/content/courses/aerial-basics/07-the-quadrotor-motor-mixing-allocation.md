# The quadrotor: motor mixing & allocation

A **quadrotor** has four fixed-pitch rotors, and the controller's job is to turn four
*desired* effects — **total thrust** and **three torques** — into four *motor*
commands. That mapping is **motor mixing** (a.k.a. **control allocation**), and it is
where the abstract dynamics meet the hardware.

**The four control quantities** the controller wants to produce:

- **`T`** — total upward thrust (altitude / vertical motion),
- **`τ_φ`** — roll torque (tilt left/right),
- **`τ_θ`** — pitch torque (tilt forward/back),
- **`τ_ψ`** — yaw torque (rotate heading).

**The four actuators:** rotor thrusts `f_1, f_2, f_3, f_4` (each `f_i = k_T ω_i²`, set
by motor speed). For the common **X-configuration** with arm length and CW/CCW
spin pattern, the four effects are **linear combinations** of the four rotor thrusts.
The **mixing matrix `M`** maps rotor thrusts → effects:

$$ \begin{bmatrix} T \\ \tau_\phi \\ \tau_\theta \\ \tau_\psi \end{bmatrix} = \underbrace{\begin{bmatrix} 1 & 1 & 1 & 1 \\ -\ell & -\ell & \ell & \ell \\ \ell & -\ell & -\ell & \ell \\ c & -c & c & -c \end{bmatrix}}_{M} \begin{bmatrix} f_1 \\ f_2 \\ f_3 \\ f_4 \end{bmatrix} $$

- Row 1: **all four** add to total thrust.
- Rows 2–3: **differences** of rotor thrusts (scaled by the moment arm `ℓ`) make roll
  and pitch torque.
- Row 4: the **CW/CCW reaction-torque** pattern (`c = k_Q/k_T`) makes yaw — the
  `+,−,+,−` signs are the alternating spin directions.

**The controller actually needs the inverse.** It computes desired `(T, τ_φ, τ_θ,
τ_ψ)`, then **allocates** them to the rotors by inverting the mixing:

$$ \begin{bmatrix} f_1 \\ f_2 \\ f_3 \\ f_4 \end{bmatrix} = M^{-1} \begin{bmatrix} T \\ \tau_\phi \\ \tau_\theta \\ \tau_\psi \end{bmatrix} $$

For a symmetric quad `M` is invertible, so the allocation is a single matrix multiply
— cheap enough to run every control cycle. Finally each rotor thrust is converted to a
motor command via `ω_i = √(f_i / k_T)`.

**Practical realities that matter:**

```
 saturation:  f_i must stay in [0, f_max] — you cannot pull DOWN (props one-way).
              If a command would go negative or exceed max, it must be CLIPPED,
              and naive clipping breaks the torque balance -> smart allocation
              PRIORITIZES attitude (keep it flying) over thrust.
 redundancy:  hexa/octocopters have MORE rotors than controls -> M is non-square,
              use the pseudo-inverse; the spare rotors give FAULT TOLERANCE
              (lose a motor and still fly).
```

Motor mixing is the clean bridge from "what torque do I want" to "how fast does each
motor spin," and the **forward (effects from thrusts) / inverse (thrusts from effects)**
pair you'll build in the lab is run, in both directions, by every flight controller.
Next, the lab implements mixing and its inverse — and you'll confirm the round-trip is
exact.

The mixing in **MATLAB** (run it in the MATLAB REPL):

```matlab
l = 0.25; c = 0.02;                          % arm length, torque/thrust ratio
M = [ 1  1  1  1;                            % total thrust
     -l  l  l -l;                            % roll
     -l -l  l  l;                            % pitch
     -c  c -c  c ];                          % yaw
u = [10; 0.5; 0; 0];                         % desired [thrust; roll; pitch; yaw]
f = M \ u;                                  % solve for the four rotor thrusts
disp('rotor thrusts:'); disp(f')
disp('recovered M*f:'); disp((M*f)')
```
