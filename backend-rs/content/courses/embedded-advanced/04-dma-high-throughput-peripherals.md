# DMA & high-throughput peripherals

If the CPU has to copy every byte from a peripheral to memory, fast data streams
(audio, ADC sweeps, displays, high-speed UART) eat all its time. **DMA** (Direct
Memory Access) is a dedicated engine that moves data **without the CPU**.

## How DMA works

You configure a **DMA channel** with a source, a destination, a count, and a
trigger (e.g. "every time the ADC finishes a conversion"). The DMA controller
then shuttles data peripheral-to-memory (or memory-to-memory) on its own,
interrupting the CPU only when the whole transfer is done.

```mermaid
flowchart LR
  ADC["ADC"] -->|each sample| DMA["DMA engine"]
  DMA -->|writes| BUF["RAM buffer"]
  DMA -->|"IRQ when full"| CPU["CPU (free until then)"]
```

## Why it matters: CPU load

Without DMA, CPU load from servicing a stream is proportional to the data rate -
at high rates the CPU does nothing but copy. With DMA, per-sample CPU cost drops
to nearly zero (just one interrupt per buffer):

```plot
{"title": "CPU load moving a data stream: polled/IRQ vs DMA (slide rate)", "xLabel": "samples per second (thousands)", "yLabel": "CPU load (%)", "xRange": [1, 100], "yRange": [0, 110], "grid": true, "controls": [{"name": "cyc", "range": [20, 200], "value": 80, "label": "cycles per sample (no DMA)"}], "functions": [{"expr": "min(100, cyc*x*1000/480000)", "label": "no DMA (per-sample CPU)"}, {"expr": "2", "label": "with DMA (one IRQ per buffer)", "color": "#16a34a"}]}
```

## Ping-pong (double) buffering

For continuous streams, use **two buffers**: DMA fills buffer A while the CPU
processes the just-filled buffer B, then they swap on each completion interrupt.
This way the CPU always has a full, stable buffer to work on and never races the
DMA engine. It is how audio codecs, camera sensors, and SDR front-ends run
gap-free.

```c
// Circular DMA from ADC into a buffer; half/full IRQs trigger processing
HAL_ADC_Start_DMA(&hadc1, (uint32_t*)adc_buf, BUF_LEN);   // runs forever
void HAL_ADC_ConvHalfCpltCallback(ADC_HandleTypeDef *h) { process(&adc_buf[0]); }
void HAL_ADC_ConvCpltCallback(ADC_HandleTypeDef *h)     { process(&adc_buf[BUF_LEN/2]); }
```

```python
# Ping-pong model: process one half while the other "fills"
buffers = [[0]*256, [0]*256]
fill, proc = 0, 1
for _ in range(4):
    # DMA fills buffers[fill]; CPU processes buffers[proc]; then swap
    fill, proc = proc, fill
```

> **Practical insight:** DMA is the single biggest lever for throughput on an
> MCU - but beware **cache coherency** on bigger parts (Cortex-M7): a buffer the
> CPU cached and the DMA wrote can disagree, so flush/invalidate cache around DMA
> regions or place them in non-cached memory.

**Next:** finding and proving bugs - debugging and testing.
