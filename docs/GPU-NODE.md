
## Persistence (important)

`/workspace` is the persistent RunPod network volume. The container overlay
(`/`, `/home/tendai` outside the symlink) is **ephemeral** and is lost when the
pod stops.

- Canonical tree: **`/workspace/VI`**, symlinked as **`~/VI`**.
- Game repack: `/workspace/VI/G6`.
- Builds write to `/workspace/VI/cnf/src/v1/target`.
- Never keep work anywhere except under `/workspace`.
- If the symlink is missing after a restart:
  `ln -sfn /workspace/VI ~/VI`

## Game install (one-time, Wine)

FitGirl's payload is FreeArc/srep; `innoextract`/`unar` cannot unpack it. Wine is
used **only** to run the installer; it is not a runtime dependency.

- **Wine:** official **WineHQ 11.0**. Ubuntu's `wine 9.0` repack crashes
  (`free(): invalid pointer`) in this container — do not use it.
- **Prefix:** `/home/tendai/wp12` (win64; ephemeral).
- **Required env:** `WINEDLLOVERRIDES="mscoree,mshtml="` — without it
  `wineboot` hangs trying to fetch Mono/Gecko.
- **Command:**
  ```sh
  export WINEPREFIX=/home/tendai/wp12 WINEDLLOVERRIDES="mscoree,mshtml="
  export DISPLAY=:1 XAUTHORITY=/home/tendai/.Xauthority TMPDIR=/home/tendai/wine-tmp
  cd /workspace/VI/G6
  wine setup.exe /VERYSILENT /SUPPRESSMSGBOXES /NORESTART /NOCANCEL /SP- \
    /DIR="Z:\\workspace\\VI\\game" /LOG="Z:\\workspace\\VI\\install.log"
  ```
- **Script:** `/workspace/VI/gpu-setup/install.sh`
- **Target:** `/workspace/VI/game` (game files land in `.../game/game/`).
- **Measured:** ~**22.6 MB/s**, single-threaded (`setup.tmp` ~56% of one core);
  estimate **2.3–3.0 h** for the full install.
- After install, locate `game_scarlett_master.exe` and point the launcher at its
  parent folder.
