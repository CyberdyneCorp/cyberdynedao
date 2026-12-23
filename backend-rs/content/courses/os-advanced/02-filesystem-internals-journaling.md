# Filesystem internals & journaling

How does a filesystem turn `/home/leo/report.txt` into bytes on a disk?

- **Inodes** — each file has an inode storing metadata (size, owner,
  permissions, timestamps) and **pointers to its data blocks**. Crucially, the
  inode has **no name**; a **directory** is just a table mapping names → inode
  numbers. That's why a single file can have multiple names (**hard links**) —
  they point to the same inode.
- **Data blocks** — the file's contents, in fixed-size blocks. Big files use
  indirect blocks (pointers to pointers) or **extents** (ranges) to scale.
- **Free-space management** — bitmaps/lists track which blocks are free.

**The crash problem:** creating a file touches several structures (inode, data
block, directory, free map). A crash between updates leaves the filesystem
**inconsistent** (e.g. a block marked used but unreferenced).

**Journaling** fixes this: write the intended changes to a **journal (log)**
first; only after they're safely logged are they applied to their real
locations. After a crash, the OS **replays** the journal — completed
transactions are finished, incomplete ones discarded — so the filesystem is
always consistent without a slow full scan (`fsck`). **Copy-on-write**
filesystems (ZFS, Btrfs) go further: never overwrite in place, so the old state
is always intact until the new one is committed — enabling cheap snapshots.
