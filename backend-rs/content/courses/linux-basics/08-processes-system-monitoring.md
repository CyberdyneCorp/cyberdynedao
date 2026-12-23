# Processes & system monitoring

A **process** is a running program. Each has a numeric **PID**, an owner, and a
parent (every process descends from `init`/`systemd`, PID 1).

## Seeing what's running

```bash
ps aux                 # every process: user, PID, %CPU, %MEM, command
ps aux | grep nginx    # just the ones matching nginx
top                    # live, sorted dashboard (q quits)
htop                   # nicer top, if installed
```

## Foreground, background & jobs

```bash
./long-task            # runs in the foreground (ties up the shell)
./long-task &          # & runs it in the background
jobs                   # list this shell's background jobs
fg %1                  # bring job 1 back to the foreground
```

`Ctrl-C` interrupts the foreground process; `Ctrl-Z` suspends it (resume with
`bg`).

## Stopping a process

```bash
kill 1234              # politely ask PID 1234 to stop (SIGTERM)
kill -9 1234           # force-kill (SIGKILL) — last resort
pkill -f long-task     # kill by name/command pattern
```

## Services with systemd

Most distributions manage long-running services with **systemd**:

```bash
systemctl status ssh           # is the SSH server running?
sudo systemctl restart nginx   # restart a service
sudo systemctl enable docker   # start it automatically at boot
journalctl -u nginx -f         # follow a service's logs
```

> `/proc/<pid>/` exposes everything the kernel knows about a process as files —
> `cat /proc/1234/status`. "Everything is a file" in action.

**Next:** wiring tools together with pipes and redirection.
