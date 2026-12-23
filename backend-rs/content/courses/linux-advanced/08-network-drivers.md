# Network drivers

A NIC driver registers a **`net_device`** and implements `net_device_ops`. The
unit of data is the **`sk_buff`** (socket buffer, "skb") — a packet plus the
headroom for headers as it travels up and down the stack.

## Registering an interface

```c
#include <linux/netdevice.h>
#include <linux/etherdevice.h>

static const struct net_device_ops my_ops = {
    .ndo_open       = my_open,        // ifconfig up   -> alloc rings, request irq
    .ndo_stop       = my_stop,        // ifconfig down
    .ndo_start_xmit = my_xmit,        // transmit one skb
    .ndo_get_stats64 = my_stats,
};

struct net_device *dev = alloc_etherdev(sizeof(struct my_priv));
dev->netdev_ops = &my_ops;
eth_hw_addr_random(dev);              // or read it from the hardware
register_netdev(dev);                 // -> appears as eth0, enp3s0, ...
```

## Transmit and receive

```c
static netdev_tx_t my_xmit(struct sk_buff *skb, struct net_device *dev)
{
    /* program the hardware to DMA skb->data (skb->len bytes) */
    dev_kfree_skb(skb);               // free once the NIC has it
    return NETDEV_TX_OK;
}
```

On receive you wrap incoming bytes in a fresh skb and push it up the stack:

```c
struct sk_buff *skb = netdev_alloc_skb(dev, len + 2);
skb_reserve(skb, 2);                  // align the IP header
skb_put(skb, len);                    // claim len bytes of payload
memcpy(skb->data, rx_buffer, len);
skb->protocol = eth_type_trans(skb, dev);
napi_gro_receive(&priv->napi, skb);   // hand to the stack
```

## NAPI — interrupt storms vs. polling

At high packet rates, one interrupt per packet melts the CPU. **NAPI** disables
RX interrupts under load and **polls** a budget of packets in softirq context,
re-enabling interrupts only when traffic drains:

```c
static int my_poll(struct napi_struct *napi, int budget)
{
    int done = process_rx(napi, budget);
    if (done < budget) {              // ran dry before the budget
        napi_complete_done(napi, done);
        enable_rx_irq(priv);          // back to interrupt-driven
    }
    return done;
}
netif_napi_add(dev, &priv->napi, my_poll);
```

The interrupt handler then just schedules NAPI (`napi_schedule`) instead of
processing packets itself — the top-half / bottom-half split again, tuned for
throughput.

**Next:** discoverable buses — PCI and USB.
