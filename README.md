# LINUX_REPLATFORM_X6

A native Linux re-platform of the Xbox Series compatibility layer ("the layer")
that runs `game_scarlett_master.exe` from a game folder the user supplies.
**No Wine at runtime.** Wine/Proton and `VIctory-xmem` are used only as a
correctness oracle on a separate machine.

## Read these first

| File | What |
|---|---|
| `STATUS.md` | Where the project is today and the single next action |
| `DECISIONS.md` | Locked decisions, with dates and rationale |
| `docs/BOOT-PLAN.md` | **Start here** — the boot-first path (B0→B7) |
| `docs/ARCHITECTURE.md` | Crate seams and contracts |
| `docs/QUALITY-BAR.md` | What "good" means; the Q-gates |
| `docs/NVIDIA-RT.md` | NVIDIA memory model + ray tracing plan |
| `docs/PORT-VS-REWRITE.md` | What is ported vs replaced, and why |
| `docs/BASELINE.md` | Survey of all 27 projects in `VI/` |
| `docs/PROJECT-PLAN.md` | Full workstreams, milestones, compute plan |
| `tasks/BACKLOG.md` | Prioritised task list |
| `tasks/BOOT-CHECKLIST.md` | Live boot checklist |

## Layout

```
LINUX_REPLATFORM_X6/
├── docs/            design, plans, decisions
├── apps/
│   └── vi-launcher/ Tauri 2 GUI (buildable without a GPU)
├── src/
│   ├── runtime -> ../../cnf/src/v1    (larp fork; becomes the real fork at M1)
│   └── README.md
└── tasks/
```

## The one-line strategy

> **Port the behaviour, replace the bindings.** Boot first on the real
> architecture, then climb the quality gates.

## Blockers

1. The game folder does not exist yet — `G6` is a FitGirl/FreeArc repack and
   must be installed first (see `docs/BOOT-PLAN.md` B0).
2. No GPU on this server: work up to device creation is CPU-only; Q2+ needs a
   machine with an NVIDIA GPU.
