# Interrupts & DMA

Two mechanisms let a driver work *with* hardware instead of busy-polling it.

## Interrupts: top half / bottom half

When hardware needs attention it raises an **IRQ**. Your handler runs in
interrupt context — it must be fast and **cannot sleep**. So you split the work:

```mermaid
flowchart LR
  HW[device raises IRQ] --> TH["top half: handler — ack, read status (fast)"]
  TH -->|schedule| BH["bottom half: workqueue/tasklet — heavy work"]
```

```c
#include <linux/interrupt.h>

static irqreturn_t my_isr(int irq, void *dev_id)
{
    struct my_dev *d = dev_id;
    u32 status = ioread32(d->base + STATUS);   // ack the hardware
    if (!(status & MY_PENDING))
        return IRQ_NONE;                        // not ours (shared line)
    schedule_work(&d->work);                    // defer the heavy lifting
    return IRQ_HANDLED;
}

devm_request_irq(&pdev->dev, irq, my_isr, IRQF_SHARED, "mydrv", d);
```

`IRQF_SHARED` lets several devices share one line — which is why a handler must
check the status register and return `IRQ_NONE` when the interrupt wasn't its.

## DMA: move data without the CPU

For bulk transfers the device reads/writes memory directly (**DMA**), and only
interrupts when done. A driver hands the device a **bus address**, not a kernel
virtual one.

### Coherent (consistent) DMA — for long-lived buffers like descriptor rings:

```c
#include <linux/dma-mapping.h>

dma_addr_t handle;
void *cpu = dma_alloc_coherent(dev, size, &handle, GFP_KERNEL);
// CPU uses `cpu`; the device uses `handle`. No explicit syncing needed.
dma_free_coherent(dev, size, cpu, handle);
```

### Streaming DMA — for a one-shot buffer you already have:

```c
dma_addr_t dma = dma_map_single(dev, buf, len, DMA_TO_DEVICE);
if (dma_mapping_error(dev, dma)) { /* bail */ }
// kick the device with `dma`, wait for completion...
dma_unmap_single(dev, dma, len, DMA_TO_DEVICE);
```

Direction (`DMA_TO_DEVICE`, `DMA_FROM_DEVICE`, `DMA_BIDIRECTIONAL`) tells the
kernel which way to flush caches. First, declare what your device can address:

```c
dma_set_mask_and_coherent(dev, DMA_BIT_MASK(64));   // 64-bit capable
```

> The pattern across real drivers: set up a **coherent** descriptor ring once,
> map each transfer **streaming**, and let a completion **interrupt** drive the
> bottom half that recycles buffers.

**Next:** the block layer — disks and the request queue.
