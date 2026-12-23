# System calls & the shell

A program can't touch hardware directly — it requests OS services through
**system calls**, the API of the kernel. The essentials (Unix):

- **Processes** — `fork` (clone the current process), `exec` (replace its image
  with a new program), `wait`, `exit`.
- **Files** — `open`, `read`, `write`, `close`, `lseek`.
- **Communication** — `pipe`, `socket`, `mmap`.

A system call **traps** into kernel mode, the kernel validates and performs the
privileged operation, then returns to your program — the controlled, checked
boundary that keeps the system safe.

The **shell** (bash, zsh) is just a user program that reads commands and orchestrates
these calls. When you run `ls | grep txt`:

```bash
ls | grep txt        # the shell: fork two processes, connect them with a pipe()
```

the shell `fork`s, sets up a `pipe` so `ls`'s output becomes `grep`'s input, and
`exec`s each command. **fork + exec** is how every program you launch comes to
life. Understanding this demystifies the shell: pipes, redirection (`>`, `<`),
and background jobs (`&`) are all thin sugar over a handful of system calls.

```bash
strace ls            # (read-only) watch the actual system calls a program makes
```
