# Process dynamics and transfer functions

**Process dynamics** is the study of how a process output changes over
*time* when an input changes - not just where it ends up, but how it gets
there. A steam-heated tank does not jump to a new temperature the instant
you open the valve; it warms gradually. That lag is what control must
work with.

The standard tool for describing dynamics is the **transfer function**. We
take a linear (or linearized) model, apply the **Laplace transform**, and
get an algebraic ratio of output to input in the frequency domain `s`:

```text
        Y(s)      output (deviation from steady state)
G(s) = ------  =  ------------------------------------
        U(s)      input  (deviation from steady state)
```

Everything is written in **deviation variables** - the difference from the
steady-state operating point - so the initial condition is zero and the
algebra stays clean.

Two features dominate almost every chemical process:

- **Time constant (tau)** - how *fast* the process responds. A large tau
  (a big well-mixed tank) is sluggish; a small tau is quick.
- **Dead time (theta)** - a pure *delay* before any response begins,
  caused by transport (fluid travelling down a pipe) or measurement lag.
  Dead time is the enemy of control: it delays the feedback.

A very common model is the **first-order plus dead time (FOPDT)** form,
the single most useful approximation in practice:

```text
              K * exp(-theta * s)
G(s)  =  ---------------------------
                tau * s  +  1

K     = process gain     (how much output moves per unit input)
tau   = time constant    (speed of response)
theta = dead time        (delay before response)
```

```mermaid
graph LR
    U["Input change U of s"] --> DT["Dead time delay theta"]
    DT --> LAG["First order lag tau"]
    LAG --> K["Gain K scales output"]
    K --> Y["Output response Y of s"]
```

Remember: a transfer function packs a process into three numbers - **gain,
time constant, dead time** - and those three numbers are what we tune the
controller against.
