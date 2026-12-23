# Platform drivers & the Device Tree

Devices on enumerable buses (PCI, USB) announce themselves. But the controllers
soldered onto an SoC — UARTs, I2C blocks, GPIO — can't be discovered. These are
**platform devices**, and the kernel learns about them from the **Device Tree**:
a data description of the hardware, separate from the driver code.

## A Device Tree node

```dts
uart0: serial@10000000 {
    compatible = "vendor,uart-1.0", "ns16550a";
    reg = <0x10000000 0x1000>;        // MMIO base and size
    interrupts = <0 42 4>;            // controller, line, flags
    clocks = <&clk_uart>;
    status = "okay";
};
```

The **`compatible`** string is the matchmaker: the driver advertises the same
string in its `of_match_table`, and the core binds them.

## The driver side

```c
#include <linux/platform_device.h>
#include <linux/of.h>

static const struct of_device_id my_of_match[] = {
    { .compatible = "vendor,uart-1.0" },
    { }                                  // sentinel
};
MODULE_DEVICE_TABLE(of, my_of_match);

static int my_probe(struct platform_device *pdev)
{
    struct resource *res = platform_get_resource(pdev, IORESOURCE_MEM, 0);
    void __iomem *base = devm_ioremap_resource(&pdev->dev, res);   // map regs
    int irq = platform_get_irq(pdev, 0);

    u32 baud;
    of_property_read_u32(pdev->dev.of_node, "current-speed", &baud); // read DT

    platform_set_drvdata(pdev, base);
    return 0;
}

static int my_remove(struct platform_device *pdev) { return 0; }   // devm cleans up

static struct platform_driver my_driver = {
    .probe  = my_probe,
    .remove = my_remove,
    .driver = {
        .name = "my-uart",
        .of_match_table = my_of_match,
    },
};
module_platform_driver(my_driver);     // generates init/exit for you
```

`platform_get_resource` and `platform_get_irq` pull the `reg` and `interrupts`
out of the matched DT node, so the *same driver* works on any board that
describes the device — only the Device Tree changes.

**Next:** responding to hardware — interrupts and DMA.
