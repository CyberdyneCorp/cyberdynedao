# Aerial robots: multirotor, fixed-wing & VTOL

An **aerial robot** (UAV — Unmanned Aerial Vehicle, or "drone") is a flying machine
that senses, decides, and acts **without a pilot on board**. What makes it a *robot*
rather than a remote-control toy is **autonomy**: an onboard loop that estimates its
own state, plans a motion, and stabilizes itself faster than any human could. To
build that loop we first need to know *what we are flying*.

Three airframe families dominate, each a different bargain between **hover, speed,
and efficiency**:

- **Multirotor** (quadcopter, hexacopter, …) — lift comes purely from spinning
  rotors. It can **hover** perfectly, take off vertically, and is mechanically
  simple (no swashplate, fixed-pitch props). The cost: it is **inherently unstable**
  and **inefficient** — every gram is held up by brute rotor thrust, so endurance is
  short (tens of minutes). The workhorse of inspection, photography, and research.
- **Fixed-wing** — a wing generates lift from **forward airspeed**, like an airplane.
  Vastly more **efficient** and long-range (hours, hundreds of km), but it **cannot
  hover** and needs a runway or launcher. Used for mapping, surveillance, and
  long-endurance missions.
- **VTOL** (Vertical Take-Off and Landing) — hybrids that **hover like a multirotor**
  yet **cruise like a fixed-wing** (tilt-rotor, tail-sitter, "quadplane"). They buy
  the best of both at the price of **mechanical and control complexity** — the
  transition between hover and forward flight is the hard part.

```
 multirotor      fixed-wing            VTOL (quadplane)
   ✛  ✛            ___/\___              ✛   ___/\___   ✛
    \/            wing + thrust          hover rotors + wing
  hover, simple   efficient, fast        hover AND cruise (complex)
  short range     no hover               transition is the hard bit
```

**Why is hovering so hard?** A hovering multirotor is like **balancing a pencil on
your fingertip in three rotational axes at once** — it is open-loop unstable, so it
*must* run a fast feedback loop (hundreds of Hz) just to stay upright. That necessity
is exactly why aerial robotics leans so heavily on the dynamics, control, and
estimation we build in this track.

This track focuses on the **multirotor** (specifically the **quadrotor**) because it
is the cleanest vehicle for learning the core ideas — frames, attitude, dynamics,
control, estimation — and then closes with a look at **fixed-wing** flight. The same
fundamentals (rigid-body motion, feedback stabilization, state estimation) carry
across all three families; the airframe just changes how forces are produced.

Before we can control a drone we must describe **where it is and which way it is
pointing**, precisely and without ambiguity. That is the job of **coordinate
frames** — next.
