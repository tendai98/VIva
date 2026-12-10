# Reboot / recovery checklist

The container's own filesystem (`/`, `/home/tendai`) is **ephemeral** — a pod
restart wipes it. Everything that matters is kept on `/workspace` and can be
rebuilt from there.

## What lives where

| Path | Persistent? | Contents |
|---|---|---|
| `/workspace/VI/game/game` | yes | title install (209 GB) |
| `/workspace/VI/proton/GE-Proton11-17-x86_64` | yes | Proton (2.3 GB) |
| `/workspace/VI/larp130/Larp` | yes | LarpCity v1.3.0 |
| `/workspace/VI/proton-pfx` | yes | Wine prefix, **saves**, settings, pipeline cache |
| `/workspace/VI/VIva` | yes | the repo (pushed to GitHub) |
| `/workspace/VI/restore-local.sh` | yes | rebuilds the fast local runtime |
| `/workspace/VI/gpu-setup-ephemeral` | yes | copy of the VNC setup scripts |
| `/home/tendai/run/*` | **no** | local runtime, rebuilt by `restore-local.sh` |
| `/home/tendai/gpu-setup` | **no** | VNC setup, copy taken to `/workspace` |
| `/dev/shm/larp-pipelines` | **no** | RAM cache, staging only |

## After a restart

```sh
# 1. Rebuild the local runtime (game, Proton, LarpCity, prefix, cache)
/workspace/VI/restore-local.sh

# 2. Start the desktop + VNC on :1 (no systemd in this container)
cp -a /workspace/VI/gpu-setup-ephemeral /home/tendai/gpu-setup
/home/tendai/gpu-setup/vnc-setup.sh

# 3. Start noVNC (browser access on the exposed port)
setsid -f websockify --web=/usr/share/novnc 80 localhost:5901

# 4. Launch the title
/home/tendai/run/run.sh
```

Or the self-provisioning launcher instead of steps 1 and 4:

```sh
/workspace/VI/VIva/scripts/viva /workspace/VI/game/game
```

## After playing

```sh
/home/tendai/run/sync-back.sh   # saves + settings -> /workspace
```

## Access

| | |
|---|---|
| VNC | `213.192.2.116:40054` (display `:1`, 1920x1080) |
| noVNC | `http://213.192.2.116:40058/vnc.html` |
| Password | `quark600` |
| SSH | `tendai@213.192.2.116 -p 40052` |

Only ports 40052 (SSH), 40054 (VNC) and 40058 (noVNC) are reachable; new port
mappings cannot be added, which rules out Sunshine/Moonlight.

## Notes

- The container denies unprivileged user namespaces, so Proton's
  pressure-vessel runtime cannot start; the harness runs Proton's `wine`
  directly.
- seccomp blocks `futex_waitv`, so Wine fsync cannot work here; expect
  server-side synchronisation.
- `/workspace` is MooseFS (network). Runtime state is copied to local disk
  because the title streams assets and the pipeline cache is tens of thousands
  of small files.
- First start after a cache change verifies pipelines and takes a while
  (minutes). Later starts are faster.

## HAVEN - the known-good configuration

`HAVEN` is the verified-working setup: it runs the title past the cutscene that
had crashed roughly ten times in a row (2 of 2 runs passed, peak GPU 89% SM,
never the 100% burst). When any experiment breaks something, restore it:

```sh
/home/tendai/run/restore-HAVEN.sh          # restore settings and launch
/home/tendai/run/restore-HAVEN.sh --files  # restore settings only
```

Copies live in:

| Path | What |
|---|---|
| `/home/tendai/run/profiles/HAVEN` | live profile (settings, options, controls, profile notes) |
| `/workspace/VI/HAVEN` | persistent copy for this pod |
| `docs/profiles/HAVEN/` | copy in the repo |

The functional part of HAVEN is `LARP_CARD_TIMES=1`: extra per-frame GPU timing
work that changes submission timing and keeps the runaway shader from engaging.
See `docs/WORKAROUND.md`.
