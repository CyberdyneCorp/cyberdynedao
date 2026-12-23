# What is Linux?

**Linux** is the open-source kernel Linus Torvalds released in 1991. The thing
you actually install — Ubuntu, Debian, Fedora, Arch — is a **distribution**: the
Linux kernel plus the GNU tools, a package manager, and a desktop or server
stack on top.

```mermaid
flowchart TB
  U[Your programs: shell, browser, servers] --> L[GNU userland: coreutils, bash]
  L --> K[Linux kernel: processes, memory, files, devices]
  K --> H[Hardware: CPU, RAM, disks, network]
```

The **kernel** is the one program that talks to the hardware and shares it
fairly between every other process. Everything else is just a program.

## The Unix philosophy

Linux inherits Unix's design rules, and they explain almost everything you'll
see:

- **Everything is a file** — regular files, directories, devices (`/dev/sda`),
  even kernel state (`/proc`, `/sys`) are read and written like files.
- **Small tools, one job each** — `ls` lists, `grep` filters, `sort` sorts.
- **Compose with pipes** — chain those small tools to do big things.
- **Text is the universal interface** — config and output are plain text you
  can read, diff, and script.

## Why it runs the world

Linux powers most web servers, all 500 of the top supercomputers, Android
phones, and nearly every cloud VM and container. Learning it is learning the
environment your code will actually run in.

**Next:** the shell — where you type commands — and moving around the filesystem.
