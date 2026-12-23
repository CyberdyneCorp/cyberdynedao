# The shell & the filesystem

The **shell** (usually `bash` or `zsh`) is the program that reads the commands
you type and runs them. The `$` is its **prompt**; you type a command and press
Enter.

## One big tree

Linux has no `C:\` drives. There is a single tree rooted at `/`, and every disk
or device is *mounted* somewhere inside it.

```mermaid
flowchart TD
  R["/"] --> home[/home/you/]
  R --> etc[/etc — config/]
  R --> usr[/usr — programs/]
  R --> var[/var — logs, spool/]
  R --> dev[/dev — devices/]
  R --> tmp[/tmp — scratch/]
```

This is the **Filesystem Hierarchy Standard**. Useful landmarks: `/etc` (system
config), `/home/<user>` (your files), `/usr/bin` (installed programs), `/var/log`
(logs), `/tmp` (temporary), `/dev` (devices), `/proc` & `/sys` (live kernel info).

## Moving around

```bash
pwd                 # print working directory — where am I?
ls                  # list files here
ls -lah             # long view, all (incl. hidden), human-readable sizes
cd /var/log         # change to an absolute path
cd ..               # up one level
cd ~                # home directory ( ~ == /home/you )
cd -                # back to the previous directory
```

Paths are **absolute** when they start at `/`, **relative** otherwise. `.` is
"here", `..` is "the parent", `~` is "my home".

## Help is built in

```bash
man ls              # the manual page (press q to quit)
ls --help           # quick option summary
type cd             # what kind of command is this?
```

> Tip: press **Tab** to auto-complete commands and paths — it saves typing and
> prevents typos.

**Next:** creating, copying, moving and finding files.
