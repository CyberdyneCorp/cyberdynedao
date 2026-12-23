# Block drivers

A **block device** stores fixed-size blocks you can address randomly — disks,
SSDs, RAM disks. Unlike a char device's byte stream, the kernel sits a whole
**block layer** between the filesystem and your driver: it batches, merges,
reorders and schedules I/O into **requests**.

```mermaid
flowchart TB
  FS[filesystem / page cache] --> BIO[bio: a block I/O unit]
  BIO --> MQ["blk-mq: per-CPU queues, merge & schedule"]
  MQ --> RQ["your queue_rq(request)"] --> DISK[(media)]
```

## Registering a disk

Modern drivers use the multi-queue API (**blk-mq**). You provide a `tag_set`
with your `queue_rq` op, allocate a `gendisk`, set its capacity and `add_disk`:

```c
#include <linux/blkdev.h>
#include <linux/blk-mq.h>

static const struct blk_mq_ops mq_ops = { .queue_rq = my_queue_rq };

dev->tag_set.ops          = &mq_ops;
dev->tag_set.nr_hw_queues = 1;
dev->tag_set.queue_depth  = 128;
blk_mq_alloc_tag_set(&dev->tag_set);

dev->gd = blk_mq_alloc_disk(&dev->tag_set, NULL, dev);
dev->gd->fops = &my_block_ops;             // block_device_operations
set_capacity(dev->gd, NSECTORS);           // size in 512-byte sectors
add_disk(dev->gd);
```

## Servicing a request

The block layer calls `queue_rq` with a `request`; you iterate its segments and
move bytes to/from the backing store:

```c
static blk_status_t my_queue_rq(struct blk_mq_hw_ctx *hctx,
                                const struct blk_mq_queue_data *bd)
{
    struct request *req = bd->rq;
    struct bio_vec bvec;
    struct req_iterator iter;
    sector_t sector = blk_rq_pos(req);             // starting sector

    blk_mq_start_request(req);
    rq_for_each_segment(bvec, req, iter) {
        void *buf = page_address(bvec.bv_page) + bvec.bv_offset;
        bool write = rq_data_dir(req) == WRITE;
        transfer(dev, sector, bvec.bv_len, buf, write);
        sector += bvec.bv_len >> 9;                // /512 bytes per sector
    }
    blk_mq_end_request(req, BLK_STS_OK);
    return BLK_STS_OK;
}
```

The unit of I/O is the **`bio`**: a description of "these pages, to/from these
sectors". The block layer merges adjacent bios into requests and picks an
**I/O scheduler** (mq-deadline, BFQ, none) before they reach you — so a RAM
disk and an NVMe SSD expose the *same* `queue_rq` interface.

**Next:** the network stack and packet-pushing drivers.
