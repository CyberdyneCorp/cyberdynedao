# Kernel APIs: lists, locking & deferred work

The kernel ships its own data structures and concurrency primitives. Four come
up constantly.

## Intrusive linked lists

You embed a `struct list_head` in your own struct and use the macros:

```c
#include <linux/list.h>

struct item {
    int value;
    struct list_head list;       // the link, embedded in the data
};

LIST_HEAD(my_list);              // the list head

list_add_tail(&it->list, &my_list);

struct item *pos;
list_for_each_entry(pos, &my_list, list)
    pr_info("value = %d\n", pos->value);
```

## Locking: spinlocks vs. mutexes

Concurrency is everywhere (SMP, interrupts, preemption). Pick by context:

| Primitive | Use when | Can sleep? |
|-----------|----------|------------|
| **spinlock** | very short critical section, or in interrupt context | **no** — busy-waits |
| **mutex** | longer section in process context | yes |

```c
DEFINE_SPINLOCK(lock);
unsigned long flags;
spin_lock_irqsave(&lock, flags);     // also disables local IRQs
/* critical section — keep it tiny */
spin_unlock_irqrestore(&lock, flags);

DEFINE_MUTEX(m);
mutex_lock(&m);
/* ... may sleep here ... */
mutex_unlock(&m);
```

Never sleep while holding a spinlock — it can deadlock the CPU.

## Timers — run something later

```c
static struct timer_list t;
static void fired(struct timer_list *t) { pr_info("ding\n"); }

timer_setup(&t, fired, 0);
mod_timer(&t, jiffies + HZ);     // fire in ~1 second (HZ ticks = 1s)
/* on cleanup */
del_timer_sync(&t);
```

## Deferred work — escape interrupt context

An interrupt handler must be fast and can't sleep. Push slow or sleepy work to a
**workqueue**, which runs in a kernel thread (process context, *can* sleep):

```c
static struct work_struct work;
static void worker(struct work_struct *w) { /* may sleep, allocate, etc. */ }

INIT_WORK(&work, worker);
schedule_work(&work);            // queue it; runs soon in a kthread
```

This **top-half / bottom-half** split — do the urgent bit in the handler,
defer the rest — is the backbone of driver interrupt handling (Advanced course).

**Next:** put it together — a character device driver.
