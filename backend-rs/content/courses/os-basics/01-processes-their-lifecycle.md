# Processes & their lifecycle

A **process** is a program *in execution* — not the file on disk, but a running
instance with its own:

- **Address space** — its private memory (code, data, heap, stack).
- **Registers & program counter** — where it is in execution.
- **Resources** — open files, sockets — tracked by the OS in a **Process
  Control Block (PCB)**.

Isolation is the point: each process thinks it has the machine to itself; the OS
keeps them apart.

## The state machine

A process moves between states as it runs and waits:

```
  new → ready ⇄ running → terminated
              ↑     │
              └─ waiting (blocked on I/O)
```

- **Ready** — could run, waiting for a CPU.
- **Running** — currently on a CPU.
- **Waiting/blocked** — paused for something (disk, network, a lock).
- The **scheduler** moves processes between *ready* and *running*; a **context
  switch** saves one process's registers and loads another's.

Processes are created by **forking** (a parent spawns a child) and cleaned up on
exit. With more processes than CPUs, the OS rapidly switches between them — fast
enough to create the *illusion* that everything runs at once. How it chooses who
runs next is **scheduling**, up next.
