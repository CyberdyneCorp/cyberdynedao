# The filesystem and navigation

Linux organises everything under a single **root** `/` — there are no drive
letters. Paths are either **absolute** (start at `/`, e.g. `/home/ana/data`) or
**relative** to your current directory. Key shortcuts: `.` is here, `..` is the
parent, `~` is your home directory.

The core navigation commands:

```bash
pwd                 # print working directory (where am I?)
ls -lah             # list, long + all + human sizes
cd /data/project    # change directory (absolute)
cd ../results       # relative: up one, into results
cd                  # with no argument, go home (~)
```

A typical scientific layout keeps data, code and results separate:

```mermaid
flowchart TB
    root["/"] --> home["/home/ana"]
    home --> proj["project/"]
    proj --> data["data/  (raw reads)"]
    proj --> scripts["scripts/  (code)"]
    proj --> results["results/  (outputs)"]
```

**Everything is a file** in Unix — even directories and devices. That uniformity
is what lets the same handful of commands manipulate genomes, configs, and
hardware. Tab-completion (press Tab) finishes file names and saves typing and
typos; the up-arrow recalls previous commands.

**Next:** creating, copying and removing files safely.
