# Scheduling and automation with cron

Routine tasks — nightly backups, weekly database refreshes, periodic QC — should
run themselves. **cron** is the Unix time-based scheduler. You edit your
schedule with `crontab -e`; each line is five time fields plus a command:

```
┌ minute (0-59)
│ ┌ hour (0-23)
│ │ ┌ day of month (1-31)
│ │ │ ┌ month (1-12)
│ │ │ │ ┌ day of week (0-6, Sun=0)
│ │ │ │ │
0 2 * * *  /home/ana/backup.sh    # every day at 02:00
0 3 * * 1  /home/ana/weekly_qc.sh # 03:00 every Monday
*/15 * * * * /home/ana/poll.sh    # every 15 minutes
```

Cron jobs run with a **minimal environment** — no `conda activate`, a bare
`PATH`. Scripts must therefore use absolute paths and activate their own
environment explicitly, and should redirect output to a log so failures are
visible:

```bash
0 2 * * * /home/ana/backup.sh >> /home/ana/logs/backup.log 2>&1
```

For one-off "run this at 3pm" use `at`; for system services, `systemd` timers.
The big idea: encode the *when* alongside the *what*, so the pipeline keeps
running with no human in the loop.

```mermaid
flowchart LR
    C[cron daemon] -->|checks every minute| T{time matches?}
    T -->|yes| R[run command]
    R --> L[append to log]
    T -->|no| W[wait]
```

**Next:** packaging tools so they install cleanly.
