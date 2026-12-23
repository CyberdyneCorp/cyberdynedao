# RTOS synchronization: semaphores, mutexes & queues

The moment two tasks share data, you have a **concurrency problem**: a context
switch can happen mid-update, leaving data half-written. RTOS primitives solve
this.

## The toolkit

| Primitive | Use | Analogy |
|-----------|-----|---------|
| **Mutex** | protect a shared resource (one owner at a time) | a key to a room |
| **Semaphore (counting)** | manage N identical resources / signal events | a tray of tickets |
| **Binary semaphore** | signal from ISR to task ("event happened") | a flag |
| **Queue** | pass data between tasks/ISR safely | a conveyor belt |

## Mutex: mutual exclusion

A **critical section** is code that must not be interrupted mid-way (e.g.
updating a shared struct). A **mutex** ensures only the task holding it runs that
section; others **block** until it is released.

```c
xSemaphoreTake(mutex, portMAX_DELAY);   // lock
shared.x = a; shared.y = b;             // critical section (atomic to others)
xSemaphoreGive(mutex);                  // unlock
```

```python
# threading.Lock is the same idea in Python
import threading
mutex = threading.Lock()
with mutex:                 # take ... give, even on exceptions
    shared_x, shared_y = a, b
```

## Queues: communicate, do not share

The cleanest pattern is to **not share memory at all** - instead pass messages
through a **queue**. An ISR or producer task posts an item; a consumer task
blocks until one arrives. This is how you get data out of a short ISR safely.

```mermaid
flowchart LR
  ISR["UART ISR (producer)"] -->|post byte| Q["queue"]
  Q -->|receive| TASK["parser task (consumer)"]
```

## Priority inversion - the famous trap

A subtle failure: a **low**-priority task holds a mutex that a **high**-priority
task needs, so the high task blocks. Then a **medium**-priority task preempts the
low one - so the medium task effectively runs ahead of the high one. This
**priority inversion** stalled NASA's Mars Pathfinder in 1997. The fix is
**priority inheritance**: the low task temporarily inherits the high task's
priority so it finishes the critical section fast.

The high task's blocked time balloons with how long the low task is preempted:

```plot
{"title": "Priority inversion: high task blocked time vs medium-task run length", "xLabel": "medium task hogging the CPU (ms)", "yLabel": "high task blocked (ms)", "xRange": [0, 20], "yRange": [0, 25], "grid": true, "controls": [{"name": "crit", "range": [0.5, 5], "value": 2, "label": "critical section length (ms)"}], "functions": [{"expr": "x + crit", "label": "without inheritance"}, {"expr": "crit", "label": "with priority inheritance", "color": "#16a34a"}]}
```

> **Practical insight:** prefer **queues** over shared variables + mutexes - they
> sidestep most races. When you must use a mutex across priorities, enable
> **priority inheritance**, and never block inside an ISR (use a queue/semaphore
> *give* from the ISR instead).

**Next:** moving data without the CPU - DMA.
