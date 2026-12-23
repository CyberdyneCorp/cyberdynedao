# Users, ownership & permissions

Linux is multi-user from the ground up. Every file has an **owner**, a **group**,
and a set of permissions for *owner / group / others*.

```bash
ls -l report.txt
# -rw-r--r-- 1 ada staff 2048 Jun 9 10:00 report.txt
```

Read that first column left to right:

```text
-   rw-   r--   r--
^   ^     ^     ^
|   owner group others
type (- file, d dir, l link)
```

`r` = read (4), `w` = write (2), `x` = execute (1). For a **directory**, `x`
means "may enter it".

## Changing permissions

```bash
chmod u+x deploy.sh        # add execute for the owner
chmod 644 report.txt       # rw-r--r-- (owner rw, others r)
chmod 755 deploy.sh        # rwxr-xr-x (runnable by all, writable by owner)
chmod -R 750 secrets/      # recurse into a directory
```

The octal trick: add the numbers per column. `7 = rwx`, `6 = rw-`, `5 = r-x`,
`4 = r--`.

## Changing owner

```bash
sudo chown ada report.txt          # change owner
sudo chown ada:devs report.txt     # owner and group
sudo chgrp devs report.txt         # group only
```

## Becoming root, carefully

`root` (UID 0) can do anything. Don't log in as root — use **`sudo`** to run a
single command with elevated rights:

```bash
sudo apt update            # run one command as root
sudo systemctl restart ssh
```

> Principle of least privilege: run as a normal user, reach for `sudo` only for
> the specific commands that need it.

**Next:** the programs that are actually running — processes.
