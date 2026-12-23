# RTOS fundamentals: tasks, scheduler & context switch

When a system has many jobs running at different rates - read a sensor at 100 Hz,
update a display at 10 Hz, service a radio whenever it interrupts - a single
super-loop gets brittle. A **Real-Time Operating System (RTOS)** lets you write
each job as an independent **task** and have a **scheduler** share the one CPU
between them.

## Tasks and the scheduler

A **task** is a function with its own **stack** that looks like it has the CPU to
itself. The **scheduler** decides which ready task runs now. Each task is in one
of a few states:

```mermaid
stateDiagram-v2
  [*] --> Ready
  Ready --> Running: scheduler picks it
  Running --> Ready: preempted / yields
  Running --> Blocked: waits (delay, queue, semaphore)
  Blocked --> Ready: event arrives
```

## Preemption and context switching

A **preemptive** scheduler (like FreeRTOS by default) can stop a running task to
run a higher-priority one that just became ready. To switch, the kernel performs
a **context switch**: save the current task's CPU registers onto its stack, load
the next task's saved registers, and resume it. On Cortex-M this is done in the
**PendSV** handler and costs a fixed, small number of cycles.

That cost is pure overhead, so switching too often wastes CPU. The fraction lost
to switching grows as the **tick rate** (how often the scheduler runs) rises:

```plot
{"title": "RTOS overhead vs scheduler tick rate (slide switch cost)", "xLabel": "tick frequency (kHz)", "yLabel": "CPU lost to context switch (%)", "xRange": [0.1, 10], "yRange": [0, 12], "grid": true, "controls": [{"name": "cyc", "range": [50, 500], "value": 200, "label": "cycles per switch"}], "functions": [{"expr": "100*cyc*x/48000", "label": "overhead % (48 MHz core)"}]}
```

## Cooperative vs preemptive

- **Cooperative** - tasks run until they voluntarily `yield`/block. Simple, no
  data races, but one greedy task hogs the CPU.
- **Preemptive** - the kernel can switch at any tick or on a higher-priority
  wake. Responsive, but you must protect shared data (next lesson).

```c
// FreeRTOS: two tasks at different priorities; the kernel time-slices them
void blink_task(void *p)  { for (;;) { led_toggle(); vTaskDelay(500); } }
void sense_task(void *p)  { for (;;) { read_adc();   vTaskDelay(10);  } }

xTaskCreate(blink_task, "blink", 128, NULL, 1, NULL);   // low priority
xTaskCreate(sense_task, "sense", 128, NULL, 3, NULL);   // higher priority
vTaskStartScheduler();
```

```python
# A cooperative model in Python: each "task" is a generator that yields control
def blink():
    while True:
        yield "led toggled"
def sense():
    while True:
        yield "adc read"
tasks = [blink(), sense()]
round_robin = [next(t) for t in tasks]    # one slice each
```

> **Practical insight:** reach for an RTOS when you have multiple, independent,
> multi-rate jobs or need clean blocking I/O. For a single tight control loop, a
> bare-metal super-loop is often simpler and more deterministic.

**Next:** the hardest part of an RTOS - sharing data safely.
