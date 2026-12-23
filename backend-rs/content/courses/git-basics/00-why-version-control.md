# Why version control?

Before version control: `report_final.doc`, `report_final_v2.doc`,
`report_final_REALLY_final.doc`. Multiply that by a team and a codebase and you
have chaos.

A **Version Control System (VCS)** records the full history of a project so you
can:

- **Track every change** — who changed what, when, and *why* (the commit
  message).
- **Travel in time** — return to any past state; recover deleted code.
- **Work in parallel** — many people on the same codebase without overwriting
  each other.
- **Experiment safely** — try ideas on a branch; throw it away or merge it.

**Git** is the de-facto standard. It's **distributed**: every clone is a full
copy of the entire history, so you can commit, branch, and view history offline,
and there's no single point of failure. (Older systems like SVN were
*centralised* — one server held history and you needed it online to commit.)

The mental model to hold onto: **Git stores snapshots, not diffs.** Each commit
captures what *all* your tracked files looked like at that moment (sharing
unchanged files efficiently under the hood). Everything else builds on that.
