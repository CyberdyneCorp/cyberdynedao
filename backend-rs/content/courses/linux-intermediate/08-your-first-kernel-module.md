# Your first kernel module

A **loadable kernel module** (`.ko`) is kernel code you can insert and remove at
runtime — no reboot. Drivers, filesystems and features ship this way.

## The smallest module

```c
#include <linux/init.h>
#include <linux/module.h>
#include <linux/kernel.h>

static int __init hello_init(void)
{
    printk(KERN_INFO "hello: module loaded\n");
    return 0;              // 0 = success; non-zero aborts the load
}

static void __exit hello_exit(void)
{
    printk(KERN_INFO "hello: module unloaded\n");
}

module_init(hello_init);
module_exit(hello_exit);

MODULE_LICENSE("GPL");     // required — non-GPL taints the kernel
MODULE_AUTHOR("Ada");
MODULE_DESCRIPTION("A first module");
MODULE_VERSION("1.0");
```

`module_init`/`module_exit` register the entry and exit points. `__init` marks
code that can be freed after load; `printk` is the kernel's `printf` (there's no
libc here), and `KERN_INFO` is its log level.

## Building & loading

A one-line `Makefile` drives the kernel's build system (kbuild):

```makefile
obj-m += hello.o
all:
	make -C /lib/modules/$(shell uname -r)/build M=$(PWD) modules
```

```bash
make                       # produces hello.ko
sudo insmod hello.ko       # insert it
lsmod | grep hello         # confirm it's loaded
dmesg | tail               # see your printk output
sudo rmmod hello           # remove it (runs hello_exit)
```

## Kernel memory & golden rules

There's no `malloc`; you allocate with `kmalloc` and **must** free it:

```c
char *buf = kmalloc(1024, GFP_KERNEL);   // GFP_KERNEL: may sleep
if (!buf) return -ENOMEM;
/* ... */
kfree(buf);
```

> Kernel code shares one address space with everything else: a null-deref or a
> leak can crash or destabilise the whole machine. Check every return, free
> everything you allocate, and use `GFP_ATOMIC` (not `GFP_KERNEL`) in code that
> can't sleep, like interrupt handlers.

**Next:** the kernel toolbox — lists, locks, timers and deferred work.
