# Files & filesystems

A **file** is the OS's abstraction for persistent, named bytes — whether on an
SSD, spinning disk, or network. A **filesystem** organises files into a
hierarchy of **directories** and tracks where each file's data physically lives.

What the OS hides for you:

- **Naming & hierarchy** — human paths (`/home/leo/report.txt`) instead of disk
  block numbers.
- **Metadata** — size, owner, permissions, timestamps (in Unix, an **inode**
  holds this plus pointers to the data blocks; the directory just maps a name to
  an inode).
- **Permissions** — who may read/write/execute (Unix `rwx` for user/group/other).
- **Open files** — a process gets a **file descriptor** (a small integer) from
  `open()`, then `read`/`write`/`seek`/`close` through it.

Everything-is-a-file is a Unix superpower: devices (`/dev/...`), pipes, and
sockets present the same `read`/`write` interface, so the same tools compose
over all of them.

Reliability matters because crashes happen mid-write. Modern filesystems use
**journaling** — record the intended change in a log first, so an interrupted
operation can be replayed or rolled back cleanly (more in Advanced).
