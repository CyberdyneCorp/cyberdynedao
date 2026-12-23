# Interrupts in depth: NVIC, priorities & latency

An **interrupt** lets hardware grab the CPU the instant something happens - a
byte arrives, a timer overflows, a pin changes - instead of the CPU polling for
it. On Cortex-M the traffic controller is the **NVIC** (Nested Vectored
Interrupt Controller).

## How an interrupt fires

```mermaid
flowchart TB
  EVT["peripheral event (e.g. UART byte)"] --> PEND["NVIC marks IRQ pending"]
  PEND --> CMP{"priority > current?"}
  CMP -->|yes| PUSH["CPU pushes context, vectors to ISR"]
  PUSH --> ISR["run ISR_Handler"]
  ISR --> POP["restore context, resume program"]
  CMP -->|no| WAIT["stays pending until allowed"]
```

The NVIC is **vectored** (each IRQ has its own handler address in the vector
table - no scanning needed) and **nested** (a higher-priority interrupt can
preempt one already running).

## Priorities and preemption

Each interrupt has a **priority number** - and on Cortex-M, **lower number =
higher priority**. A higher-priority IRQ preempts a running lower-priority ISR;
equal priorities wait their turn. You split the priority bits into
**preemption** (can interrupt others) and **sub-priority** (tie-break order)
groups.

## Latency

**Interrupt latency** is the delay from the event to the first instruction of
your ISR. On Cortex-M the hardware entry is a fixed ~12 cycles, but the *total*
latency you actually see is inflated by any higher- or equal-priority ISR
already running, and by code that disables interrupts. The more time spent with
interrupts masked, the worse the worst case:

```plot
{"title": "Worst-case interrupt latency vs time spent with IRQs masked", "xLabel": "longest critical section (us)", "yLabel": "worst-case latency (us)", "xRange": [0, 20], "yRange": [0, 25], "grid": true, "controls": [{"name": "entry", "range": [0.1, 3], "value": 0.5, "label": "hardware entry (us)"}], "functions": [{"expr": "x + entry", "label": "latency = mask time + entry"}]}
```

## ISR best practices

- **Keep ISRs short.** Do the urgent minimum (grab the byte, clear the flag, set
  a flag/queue an event) and let the main loop do the heavy work.
- **Clear the interrupt flag**, or it re-fires forever.
- **Share data carefully.** Variables touched by both an ISR and the main code
  must be `volatile`, and multi-byte updates need a brief critical section.

```c
volatile uint8_t rx_byte;
volatile uint8_t rx_ready;

void USART2_IRQHandler(void) {     // short and sharp
    rx_byte  = USART2->RDR;        // read clears the RXNE flag
    rx_ready = 1;                  // signal the main loop
}
```

```python
rx_byte = 0
rx_ready = False

def on_uart_irq(received):   # conceptual ISR: do the minimum, signal, return
    global rx_byte, rx_ready
    rx_byte = received
    rx_ready = True
```

> **Practical insight:** never call slow or blocking code (printf, a long delay,
> a flash write) inside an ISR. The golden rule is "ISRs signal, the main loop
> works."

**Next:** the three serial buses every embedded engineer must know.
