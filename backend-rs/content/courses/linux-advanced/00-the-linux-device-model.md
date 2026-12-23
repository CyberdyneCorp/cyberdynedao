# The Linux device model

Hardware enumeration in Linux is built on three abstractions that snap together:
**buses**, **devices** and **drivers**. A bus discovers devices; the core matches
each device to a driver that claims to support it; the driver's **`probe`** runs
to bring it up, and **`remove`** tears it down.

```mermaid
flowchart TB
  BUS[Bus: PCI / USB / platform] -->|enumerates| DEV[Device]
  DRV[Driver: id_table] -->|registers with bus| BUS
  BUS -->|match device.id == driver.id| M{match?}
  M -->|yes| P[driver.probe device] --> READY[device live]
  M -->|no| SKIP[left unbound]
```

## Match, then probe

Every driver carries an **id_table** — the devices it supports. The bus core
compares each discovered device against every driver's table; on a hit it calls
that driver's `probe(device)`. Probe is where you map registers, request IRQs,
allocate state and register with the relevant subsystem. `remove` (or
`disconnect`) undoes it, in reverse.

This is identical in shape to the `file_operations` model from the Intermediate
course — a table of callbacks the core invokes — just at the device level.

## Everything shows up in sysfs

The model is mirrored under `/sys` as files you can read:

```bash
ls /sys/bus/pci/devices/        # every PCI device
ls /sys/class/net/              # every network interface
ls /sys/module/                 # every loaded module
udevadm info /dev/sda           # the device's attributes & path
```

## Managed resources (devm)

Probe paths are error-prone: acquire five things, and any failure must release
the earlier four. **`devm_*`** helpers tie a resource's lifetime to the device —
the core frees them automatically on remove or probe failure:

```c
void *p   = devm_kzalloc(&pdev->dev, size, GFP_KERNEL);
void __iomem *io = devm_ioremap_resource(&pdev->dev, res);
devm_request_irq(&pdev->dev, irq, handler, 0, "mydrv", priv);
```

No matching `free`/`iounmap`/`free_irq` needed — that eliminates a whole class
of cleanup bugs.

**Next:** the most common driver type — platform drivers and the Device Tree.
