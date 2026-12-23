# Kernel architectures; VMs vs containers

**How much lives in the kernel?**

- **Monolithic kernel** (Linux) — drivers, filesystems, networking all run in
  kernel space. Fast (no boundary crossings) but large; a driver bug can crash
  the system. Linux mitigates this with **loadable modules**.
- **Microkernel** (QNX, seL4) — only the bare minimum (scheduling, IPC, memory)
  in the kernel; drivers and filesystems run as **user-space services**. More
  robust and secure (a crashed driver doesn't take down the kernel) but pays for
  extra message-passing. Favoured in high-reliability/embedded systems.
- **Hybrid** (Windows NT, macOS XNU) — pragmatic blends.

**Isolating whole environments:**

- **Virtual machines** — a **hypervisor** runs multiple guest OSes, each with its
  own kernel, on virtual hardware. Strong isolation; heavyweight (full OS per VM).
- **Containers** (Docker) — processes sharing the **host kernel**, isolated by
  kernel features (**namespaces** for what they see, **cgroups** for how much
  they use). Near-native speed, seconds to start, tiny images — but weaker
  isolation than VMs since they share a kernel.

The rule of thumb: **containers** for packaging and scaling app workloads
(your DevOps courses); **VMs** when you need different/again-isolated kernels or
stronger security boundaries. Both rest on the same OS primitives this track
has covered.
