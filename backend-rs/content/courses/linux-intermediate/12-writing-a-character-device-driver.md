# Writing a character device driver

A **character device** moves a stream of bytes — a serial port, `/dev/null`,
a sensor. To user space it's just a file in `/dev`; `open`/`read`/`write`/`close`
on that file land in *your* driver via a `file_operations` table.

```mermaid
flowchart LR
  U["user: read(fd, ...)"] --> V[VFS] --> F[".read in file_operations"] --> D[your driver code]
```

## The file_operations table

```c
#include <linux/fs.h>
#include <linux/uaccess.h>

static int     dev_open(struct inode *inode, struct file *file);
static int     dev_release(struct inode *inode, struct file *file);
static ssize_t dev_read(struct file *f, char __user *ubuf, size_t len, loff_t *off);
static ssize_t dev_write(struct file *f, const char __user *ubuf, size_t len, loff_t *off);

static const struct file_operations fops = {
    .owner   = THIS_MODULE,
    .open    = dev_open,
    .release = dev_release,
    .read    = dev_read,
    .write   = dev_write,
};
```

## Crossing the user/kernel boundary

A user pointer (`__user`) must **never** be dereferenced directly — it belongs
to another address space and may be malicious or unmapped. Use the safe copies:

```c
static char store[256];

static ssize_t dev_read(struct file *f, char __user *ubuf, size_t len, loff_t *off)
{
    size_t n = min(len, sizeof(store));
    if (copy_to_user(ubuf, store, n))     // kernel -> user
        return -EFAULT;
    return n;                              // bytes delivered
}

static ssize_t dev_write(struct file *f, const char __user *ubuf, size_t len, loff_t *off)
{
    size_t n = min(len, sizeof(store));
    if (copy_from_user(store, ubuf, n))   // user -> kernel
        return -EFAULT;
    return n;
}
```

## Registering the device

Allocate a device number, bind your `fops` with a `cdev`, and create the
`/dev` node so user space can reach it:

```c
static dev_t devno;
static struct cdev cdev;
static struct class *cls;

static int __init drv_init(void)
{
    alloc_chrdev_region(&devno, 0, 1, "mychar");   // pick a major/minor
    cdev_init(&cdev, &fops);
    cdev_add(&cdev, devno, 1);
    cls = class_create("mychar");
    device_create(cls, NULL, devno, NULL, "mychar"); // -> /dev/mychar
    return 0;
}

static void __exit drv_exit(void)
{
    device_destroy(cls, devno);
    class_destroy(cls);
    cdev_del(&cdev);
    unregister_chrdev_region(devno, 1);             // teardown in reverse
}
```

Test it like any file:

```bash
echo "hi" | sudo tee /dev/mychar     # calls dev_write
sudo cat /dev/mychar                 # calls dev_read
```

## ioctl — out-of-band commands

Reads and writes move data; **`ioctl`** issues commands (reset, set a mode).
Encode each command with the `_IO*` macros so the size and direction are checked:

```c
#define MYDEV_MAGIC 'm'
#define MYDEV_RESET     _IO(MYDEV_MAGIC, 0)
#define MYDEV_SET_VALUE _IOW(MYDEV_MAGIC, 1, int)   // user writes an int
#define MYDEV_GET_VALUE _IOR(MYDEV_MAGIC, 2, int)   // user reads an int
```

> You've now crossed from user space into the kernel and back. The **Advanced**
> course builds on this `probe`/`file_operations` model for real hardware:
> platform, block, network, PCI and USB drivers, plus interrupts and DMA.

**Next:** check your knowledge.
