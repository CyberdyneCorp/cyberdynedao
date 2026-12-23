# Kernel space vs. user space

Linux runs code in two privilege worlds. **User space** is where your programs
live, isolated from each other and from the hardware. **Kernel space** is the
privileged core that owns the hardware and arbitrates access to it.

```mermaid
flowchart TB
  subgraph U[User space — unprivileged]
    A[your app] & B[bash] & C[nginx]
  end
  subgraph K[Kernel space — privileged]
    SC[System call interface]
    SUB[Subsystems: process, memory, VFS, net, drivers]
  end
  A & B & C -->|syscall| SC --> SUB --> HW[Hardware]
```

A user program can't touch hardware or another process's memory directly. When
it needs the kernel to do something privileged — open a file, send a packet,
fork — it makes a **system call**, which switches the CPU into kernel mode,
runs the kernel's handler, and switches back.

## A monolithic (but modular) kernel

Linux is **monolithic**: the scheduler, memory manager, filesystems, network
stack and drivers all run in one kernel address space (fast — no message
passing between them). But it's also **modular**: drivers and features can be
loaded and unloaded at runtime as **kernel modules** (later in this course).

## The major subsystems

| Subsystem | Responsibility |
|-----------|----------------|
| Process scheduler | which task runs on which CPU, and when |
| Memory management | virtual memory, paging, the page cache |
| VFS | a uniform file interface over every filesystem |
| Network stack | sockets, TCP/IP, packet routing |
| Device drivers | the code that speaks to real hardware |

## Watching syscalls

`strace` shows the exact system calls a program makes — the boundary in action:

```bash
strace -f ls /tmp        # trace ls; -f follows child processes
strace -c ls             # a summary count of each syscall
```

**Next:** the file syscalls — open, read, write, close — from C.
