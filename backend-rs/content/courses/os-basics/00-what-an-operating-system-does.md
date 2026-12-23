# What an operating system does

An **operating system (OS)** is the software layer between your programs and the
hardware. It's a **resource manager** and an **abstraction provider**:

- **Manages resources** — shares the CPU, memory, disk, and devices among many
  programs fairly and safely.
- **Provides abstractions** — your program says "open this file" or "allocate
  memory", not "move the disk head to cylinder 9" or "set these RAM chips". The
  OS turns clean abstractions (processes, files, sockets) into messy hardware
  operations.
- **Isolates and protects** — one buggy or malicious program can't crash the
  others or read their memory.

## Kernel vs user space

The OS runs in two privilege levels enforced by the CPU:

- **Kernel space** — the core OS, full hardware access (scheduling, memory
  management, device drivers). A crash here takes down the machine.
- **User space** — your applications, sandboxed. They can't touch hardware
  directly; they must **ask** the kernel.

That "ask" is a **system call** — a controlled doorway into the kernel (`read`,
`write`, `fork`, `mmap`). The CPU traps into kernel mode, the kernel does the
privileged work, and returns. This boundary is what makes a multi-user,
multi-program machine both possible and safe.
