# Debugging kernel code

In user space a crash is a core dump; in the kernel a bad pointer can take down
the machine. These are the tools that keep that rare.

## printk and dynamic debug

`printk` has log levels; `pr_*` are the shorthands. Read them with `dmesg`:

```c
pr_err("mydrv: probe failed: %d\n", ret);
pr_info("mydrv: %u packets\n", n);
dev_dbg(&pdev->dev, "register state: %#x\n", val);   // ties msg to the device
```

`dev_dbg`/`pr_debug` are compiled in but **off** by default — flip them on at
runtime without recompiling:

```bash
echo 'module mydrv +p' > /sys/kernel/debug/dynamic_debug/control
dmesg -w                                    # watch the log live
```

## Reading an oops

A null-deref or bad access prints an **oops/panic**: the failing instruction,
the registers, and a **call trace**. Decode the trace to the exact line:

```bash
./scripts/decode_stacktrace.sh vmlinux < oops.txt
addr2line -e mydrv.ko 0x4f2               # offset -> file:line
```

`BUG_ON(cond)` panics on an invariant; `WARN_ON_ONCE(cond)` logs a trace once
and keeps going — prefer `WARN` for recoverable surprises.

## ftrace — trace the live kernel

`ftrace` records the kernel's own function calls with near-zero overhead:

```bash
cd /sys/kernel/tracing
echo function > current_tracer
echo my_probe > set_ftrace_filter
cat trace                                  # see who called what, with timings
```

`trace_printk()` from your code lands in this same buffer — far cheaper than
`printk` for hot paths.

## The sanitizers

Build the kernel (or your module) with these and the bugs announce themselves:

| Tool | Catches |
|------|---------|
| **KASAN** | use-after-free, out-of-bounds memory access |
| **KMEMLEAK** | leaked allocations (`kmalloc` never freed) |
| **lockdep** | lock-ordering deadlocks, *before* they happen |
| **KGDB** | source-level breakpoints over a serial console |

> Order of attack: reproduce, read `dmesg`, turn on `dynamic_debug`, then reach
> for `ftrace` and the sanitizers. Most driver bugs are a missing return check,
> an unfreed resource, or a sleep under a spinlock — all three are exactly what
> KASAN, KMEMLEAK and lockdep are built to surface.

**Next:** check your knowledge.
