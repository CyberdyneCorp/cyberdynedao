# PCI & USB drivers

PCI and USB are **enumerable** buses: devices announce a vendor/product id, the
core matches a driver's `id_table`, and calls `probe`. Same device model as
before — only the bus glue differs.

## PCI

```c
#include <linux/pci.h>

static const struct pci_device_id ids[] = {
    { PCI_DEVICE(0x8086, 0x1234) },   // vendor, device
    { 0, }
};
MODULE_DEVICE_TABLE(pci, ids);

static int my_probe(struct pci_dev *pdev, const struct pci_device_id *id)
{
    pci_enable_device(pdev);
    pci_request_regions(pdev, "mydrv");
    pci_set_master(pdev);                          // allow it to DMA

    void __iomem *regs = pci_iomap(pdev, 0, 0);    // map BAR 0

    int n = pci_alloc_irq_vectors(pdev, 1, 1, PCI_IRQ_MSIX | PCI_IRQ_MSI);
    request_irq(pci_irq_vector(pdev, 0), my_isr, 0, "mydrv", priv);
    return 0;
}

static struct pci_driver my_pci = {
    .name = "mydrv", .id_table = ids,
    .probe = my_probe, .remove = my_remove,
};
module_pci_driver(my_pci);
```

A PCI device exposes its registers through **BARs** (Base Address Registers);
`pci_iomap` maps one into kernel space, then `ioread32`/`iowrite32` touch the
registers. `pci_set_master` enables bus-mastering DMA; **MSI/MSI-X** are
message-signalled interrupts (no shared IRQ line).

## USB

```c
#include <linux/usb.h>

static const struct usb_device_id ids[] = {
    { USB_DEVICE(0x1234, 0x5678) },
    { }
};
MODULE_DEVICE_TABLE(usb, ids);

static int my_probe(struct usb_interface *intf, const struct usb_device_id *id)
{
    struct usb_device *udev = interface_to_usbdev(intf);
    /* walk intf->cur_altsetting to find bulk-in/out endpoints */
    usb_set_intfdata(intf, dev);
    return 0;
}
```

USB transfers ride a **URB** (USB Request Block) — built, submitted, and
completed via a callback:

```c
struct urb *urb = usb_alloc_urb(0, GFP_KERNEL);
usb_fill_bulk_urb(urb, udev, usb_rcvbulkpipe(udev, ep_in),
                  buf, len, on_complete, dev);
usb_submit_urb(urb, GFP_KERNEL);          // async; on_complete() runs later
```

(For simple, synchronous transfers `usb_bulk_msg` / `usb_control_msg` block
until done.) USB is hot-pluggable, so `disconnect` can fire at any time — your
driver must cancel in-flight URBs and stop touching the device immediately.

**Next:** what to do when a driver misbehaves — kernel debugging.
