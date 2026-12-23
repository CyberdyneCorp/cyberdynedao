# Interphase mass transfer and two-film theory

Most separations move a species **across a phase boundary** - a solute out
of a gas into a liquid, out of one liquid into another. The **two-film
theory** (Whitman) is the classic, workable picture: on each side of the
interface sits a stagnant **film** in which all the resistance lives, and
**at the interface the two phases are in equilibrium**.

So the journey has two resistances in series: diffuse through the gas film,
then diffuse through the liquid film. At the interface, the gas- and
liquid-side compositions are linked by an equilibrium relation - often
**Henry's law**, p_A = H . x_A.

Because interface compositions are hard to measure, we combine both films
into an **overall coefficient** driven by an easily computed difference: the
bulk composition versus the composition that *would* be in equilibrium with
the other bulk phase (the star, `*`, state):

```text
Flux, gas-side overall form:
  N_A = K_y * (y_A - y_A*)      y_A* = value in equilibrium with x_A,bulk

Resistances add in series (like resistors). With m the slope of the
equilibrium line (y = m x):

  1 / K_y  =  1 / k_y  +  m / k_x
  \_____/     \____/     \____/
   overall      gas       liquid
                film       film
```

Which film controls? Compare the terms:

- **Gas-film control** - when m is small (very soluble gas, e.g. ammonia in
  water); the 1/k_y term dominates. Speed it up by improving the gas side.
- **Liquid-film control** - when m is large (sparingly soluble gas, e.g.
  oxygen or CO2 in water); the m/k_x term dominates. Improve the liquid side.

A worked split of the resistance:

```text
Given: k_y = 0.010, k_x = 0.020 (mol/m^2.s), equilibrium slope m = 2.0
  1/K_y = 1/0.010 + 2.0/0.020 = 100 + 100 = 200
  Gas-film share  = 100/200 = 50 percent
  Liquid-film share = 100/200 = 50 percent
Raise m to 20 and the liquid film holds 91 percent of the resistance -
so a sparingly soluble gas is liquid-film controlled.
```

```mermaid
graph LR
    GB["Gas bulk y"] --> GF["Gas film resistance"]
    GF --> INT["Interface at equilibrium"]
    INT --> LF["Liquid film resistance"]
    LF --> LB["Liquid bulk x"]
    SLOPE["Equilibrium slope m sets the split"] --> INT
```

Remember: transfer between phases is two film resistances in series with
equilibrium at the interface; roll them into an overall K, and the slope of
the equilibrium line tells you which side to improve.
