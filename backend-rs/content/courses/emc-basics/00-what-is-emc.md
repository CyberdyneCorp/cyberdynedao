# What is EMC?

**Electromagnetic Compatibility (EMC)** is a device's ability to **work correctly
in its electromagnetic environment** without itself being a source of intolerable
interference to others. Every switching circuit both **radiates** electromagnetic
energy and is **susceptible** to it, so EMC is the discipline of keeping electronics
electromagnetically "polite" and "robust" at once.

It splits into two halves — and you must engineer both:

- **Emissions** — the interference your device **produces** (and must keep below
  legal limits). Conversely, the source side.
- **Immunity / Susceptibility** — your device's ability to **withstand**
  interference from outside without malfunctioning. The victim side.

Each of those has two coupling categories:

```
              Emissions            Immunity
Conducted   noise OUT on cables   noise IN on cables/power
Radiated    fields OUT through    fields IN through the
            air/space             air/space
```

**Why it's not optional:**

- **It's the law.** You **cannot legally sell** most electronics without passing
  EMC: **FCC** (USA), the **CE/EMC Directive** (Europe), and equivalents worldwide.
  Failing EMC late is a classic, expensive product-launch killer.
- **It's about function.** Interference causes real failures: a switching regulator
  corrupting a sensor reading, a motor drive resetting a microcontroller, a phone
  buzzing in a speaker, a medical device misbehaving near a transmitter.
- **EMI ≠ EMC.** **EMI** (ElectroMagnetic Interference) is the *problem* — the
  unwanted energy. **EMC** is the *goal* — coexisting compatibly. EMC engineering
  manages EMI.

The unifying model for everything in this track is **source → coupling path →
victim**: interference needs all three. You fix an EMC problem by attacking any one
— **reduce the source** (slow edges, spread spectrum), **break the path** (shield,
filter, separate, ground properly), or **harden the victim** (filtering, immunity
design). EMC is often called a "black art," but it's really disciplined application
of a few physical principles — return current, dB budgets, loops as antennas — that
this track makes concrete. And designing for it **early** is vastly cheaper than
chasing failures in the test chamber.
