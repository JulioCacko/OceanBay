#!/usr/bin/env bash
set -euo pipefail

# Launch the packaged Windows launcher through umu-run. The caller selects the
# Proton installation and prefix, which keeps Steam and other prefixes intact.
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd -P)"
launcher="${OCEANBAY_LAUNCHER:-$root/OceanBay.exe}"

if [[ ${1:-} == "--help" ]]; then
    printf '%s\n' 'Usage: PROTONPATH=/path/to/proton WINEPREFIX=/path/to/prefix ./linux/run-launcher.sh [launcher arguments...]'
    exit 0
fi
if ! command -v umu-run >/dev/null 2>&1; then
    printf '%s\n' 'umu-run is required.' >&2
    exit 1
fi
if [[ ! -f "$launcher" ]]; then
    printf 'Launcher not found: %s\n' "$launcher" >&2
    exit 1
fi
if [[ -z ${PROTONPATH:-} || ! -f "$PROTONPATH/proton" ]]; then
    printf '%s\n' 'Set PROTONPATH to a Proton installation containing the proton executable.' >&2
    exit 1
fi
if [[ -z ${WINEPREFIX:-} ]]; then
    printf '%s\n' 'Set WINEPREFIX to a dedicated Proton prefix.' >&2
    exit 1
fi
export GAMEID="${GAMEID:-umu-default}"
cd "$(dirname "$launcher")"
exec umu-run "$launcher" "$@"
