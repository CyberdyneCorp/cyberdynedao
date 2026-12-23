# Packages, networking & SSH

## Installing software

You don't download installers — a **package manager** fetches and installs from
trusted repositories, resolving dependencies for you. Which one depends on the
distro family:

| Family | Manager | Install | Update index |
|--------|---------|---------|--------------|
| Debian/Ubuntu | `apt` | `sudo apt install git` | `sudo apt update` |
| Fedora/RHEL | `dnf` | `sudo dnf install git` | `sudo dnf check-update` |
| Arch | `pacman` | `sudo pacman -S git` | `sudo pacman -Sy` |

```bash
sudo apt update              # refresh the package list
sudo apt install htop        # install
sudo apt upgrade             # upgrade everything installed
apt search nginx             # find a package
```

## Looking at the network

```bash
ip addr                      # your interfaces and IP addresses
ping -c 3 example.com        # is the host reachable?
ss -tulpn                    # listening TCP/UDP ports (who's serving)
curl -I https://example.com  # fetch HTTP headers
dig example.com              # DNS lookup
```

## SSH — working on remote machines

**SSH** gives you an encrypted shell on another machine — the bedrock of server
work.

```bash
ssh ada@server.example.com           # open a remote shell
ssh -p 2222 ada@host                 # non-default port
scp report.txt ada@host:/tmp/        # copy a file to the server
scp ada@host:/var/log/app.log .      # copy one back
```

### Key-based login (no passwords)

```bash
ssh-keygen -t ed25519                # generate a key pair (once)
ssh-copy-id ada@host                 # install your public key on the server
```

After that, `ssh ada@host` logs you in with the key — more secure and no typing
passwords. Keep the **private** key (`~/.ssh/id_ed25519`) secret; only the
`.pub` ever leaves your machine.

> These seven lessons are the daily-driver toolkit. The **Intermediate** course
> goes under the hood: system calls, processes in C, and your first kernel module.

**Next:** check what you've learned.
