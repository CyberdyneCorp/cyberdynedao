# First- and second-order process response

When you make a **step change** in an input, the shape of the output tells
you the order of the process.

## First-order response

A single capacity - one well-mixed tank, one lag - gives a smooth
exponential approach to the new value. For a step of size `M` in the input
of a first-order process with gain `K` and time constant `tau`:

```text
y(t)  =  K * M * (1 - exp(-t / tau))

At t = tau     -> 63.2 percent of the final change is complete
At t = 3*tau   -> about 95 percent complete
At t = 5*tau   -> about 99 percent (practically settled)
```

So `tau` is read straight off a step test: the time to reach 63.2 percent
of the final value. No overshoot ever - a first-order process only *lags*.

## Second-order response

Put two capacities in series, or add inertia (a valve actuator, a
recycle), and you get a **second-order** system, characterised by a
**natural period** and a **damping ratio (zeta)**:

```text
                    K
G(s) = --------------------------------
        tau^2 * s^2 + 2*zeta*tau*s + 1

zeta > 1   overdamped   -> slow, no overshoot (two real lags)
zeta = 1   critically damped -> fastest with no overshoot
zeta < 1   underdamped  -> oscillates and overshoots before settling
```

Underdamped responses **overshoot** and ring - important, because an
aggressively tuned control loop turns an otherwise sluggish process into
an oscillating second-order-like one.

```mermaid
graph TD
    STEP["Step input change"] --> ORDER["Process order"]
    ORDER --> FIRST["First order smooth exponential"]
    ORDER --> SECOND["Second order"]
    FIRST --> TAU["Reaches 63 percent at one tau"]
    SECOND --> OVER["Underdamped overshoots and rings"]
    SECOND --> CRIT["Critically damped fast no overshoot"]
```

Remember: first-order lags but never overshoots; second-order *can*
overshoot and oscillate, and the damping ratio zeta decides which.
