# Event-driven firmware & state machines

As firmware grows, a flat super-loop full of flags becomes a tangle. The cure is
to think in **events** and **states**: the system sits in a well-defined state
and **transitions** when an event arrives.

## Three ways to structure firmware

| Approach | Idea | Good for |
|----------|------|----------|
| **Super-loop** | poll everything every pass | tiny, simple devices |
| **FSM** (finite state machine) | explicit states + transitions | most event-driven firmware |
| **RTOS** | independent tasks + a scheduler | complex, multi-rate systems (Advanced) |

The FSM is the sweet spot for an enormous range of products: a vending machine,
a microwave, a BLE connection, a charger's charge cycle.

## A finite state machine

Define the **states**, the **events**, and the **transition** for each (state,
event) pair. Example: a door lock.

```mermaid
stateDiagram-v2
  [*] --> Locked
  Locked --> Unlocked: correct_code
  Locked --> Alarm: too_many_tries
  Unlocked --> Locked: timeout
  Alarm --> Locked: reset
```

The whole behaviour lives in one readable table, not scattered flags. Adding a
state or event is a local change, and it is easy to prove every case is handled.

```c
typedef enum { LOCKED, UNLOCKED, ALARM } State;
State next_state(State s, Event e) {
    switch (s) {
        case LOCKED:
            if (e == CORRECT_CODE)    return UNLOCKED;
            if (e == TOO_MANY_TRIES)  return ALARM;
            return LOCKED;
        case UNLOCKED:
            return (e == TIMEOUT) ? LOCKED : UNLOCKED;
        case ALARM:
            return (e == RESET) ? LOCKED : ALARM;
    }
    return s;
}
```

```python
TRANSITIONS = {
    ("LOCKED", "correct_code"): "UNLOCKED",
    ("LOCKED", "too_many_tries"): "ALARM",
    ("UNLOCKED", "timeout"): "LOCKED",
    ("ALARM", "reset"): "LOCKED",
}
state = "LOCKED"
event = "correct_code"
state = TRANSITIONS.get((state, event), state)   # -> "UNLOCKED"
```

## Event-driven plus sleep = efficient

Combine the FSM with the power lesson: stay asleep until an **event** (an
interrupt-posted message) arrives, process the transition, then sleep again. CPU
activity becomes a series of short spikes around events instead of a busy loop:

```plot
{"title": "Event-driven CPU activity: short bursts, mostly idle", "xLabel": "time", "yLabel": "CPU active", "xRange": [0, 12], "yRange": [-0.2, 1.3], "grid": true, "functions": [{"expr": "(abs(x-2)<0.3) + (abs(x-5)<0.3) + (abs(x-9)<0.3)", "label": "active during events only"}]}
```

> **Practical insight:** if you find yourself adding "mode" booleans and nested
> ifs to a super-loop, you have an implicit state machine - make it explicit. A
> transition table is easier to test, document, and hand to the next engineer.

**Next:** decode a serial frame and drive an FSM in a runnable lab.
