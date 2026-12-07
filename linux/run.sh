#!/usr/bin/env bash
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd -P)"
SCRIPT_PATH="$SCRIPT_DIR/$(basename "${BASH_SOURCE[0]}")"
# shellcheck source=/dev/null
source "$SCRIPT_DIR/common.sh"

REPO_ROOT="$(ocean_bay_repo_root)"
ocean_bay_load_config "$REPO_ROOT"

DRY_RUN=0
RUN_SETUP=0
NO_TAIL=0
PRINT_ENV=0
PROFILE="release"
GAME_ARG=""
PASS_ARGS=()

usage() {
  cat <<'EOF'
Usage: linux/run.sh [options] [game_exe_or_dir] [-- extra ocean-bay args...]

Launch an Xbox Series title via ocean-bay.exe inside Proton (umu-run).

Options:
  --dry-run                Prepare without passing --execute to ocean-bay.exe
  --setup                  Run linux/setup.sh before launching
  --profile <name>         Binary profile: release (default), diag, or tracy
  --gpu <auto|nvidia|amd>  Override GPU vendor detection
  --no-tail                Do not stream play.log to stdout while running
  --print-env              Print resolved environment and command, then exit
  -h, --help               Show this help message
EOF
}

ORIG_ARGS=("$@")
while [[ $# -gt 0 ]]; do
  case "$1" in
    --dry-run)
      DRY_RUN=1
      shift
      ;;
    --setup)
      RUN_SETUP=1
      shift
      ;;
    --profile)
      if [[ $# -lt 2 ]]; then
        printf 'error: --profile requires an argument.\n' >&2
        exit 1
      fi
      PROFILE="$2"
      shift 2
      ;;
    --gpu)
      if [[ $# -lt 2 ]]; then
        printf 'error: --gpu requires auto, nvidia, or amd.\n' >&2
        exit 1
      fi
      export OCEAN_BAY_LINUX_GPU="$2"
      shift 2
      ;;
    --no-tail)
      NO_TAIL=1
      shift
      ;;
    --print-env)
      PRINT_ENV=1
      shift
      ;;
    -h|--help)
      usage
      exit 0
      ;;
    --)
      shift
      PASS_ARGS+=("$@")
      break
      ;;
    -*)
      PASS_ARGS+=("$1")
      shift
      ;;
    *)
      if [[ -z "$GAME_ARG" ]]; then
        GAME_ARG="$1"
      else
        PASS_ARGS+=("$1")
      fi
      shift
      ;;
  esac
done

case "$PROFILE" in
  release|diag|tracy) ;;
  *)
    printf 'error: invalid profile "%s" (expected release, diag, or tracy).\n' "$PROFILE" >&2
    exit 1
    ;;
esac

if [[ "$RUN_SETUP" -eq 1 && "$PRINT_ENV" -eq 0 ]]; then
  "$SCRIPT_DIR/setup.sh"
fi

if [[ "$PRINT_ENV" -eq 0 ]] && ! command -v umu-run >/dev/null 2>&1; then
  ocean_bay_reexec_in_nix "$REPO_ROOT" "$SCRIPT_PATH" "${ORIG_ARGS[@]}" || true
  printf 'error: umu-run is required to launch ocean-bay under Proton.\n' >&2
  if [[ -f "$REPO_ROOT/flake.nix" ]]; then
    printf 'Install umu-launcher or run: nix develop "%s"\n' "$REPO_ROOT" >&2
  else
    printf 'Install umu-launcher.\n' >&2
  fi
  exit 1
fi

GAME_INPUT="${GAME_ARG:-${OCEAN_BAY_GAME_EXE:-}}"
if [[ -z "$GAME_INPUT" ]]; then
  printf 'error: no game executable specified.\n' >&2
  printf 'Pass /path/to/game_scarlett_master.exe or set OCEAN_BAY_GAME_EXE in ~/.config/ocean-bay/linux.env.\n' >&2
  exit 1
fi

if [[ -d "$GAME_INPUT" ]]; then
  if [[ -f "$GAME_INPUT/game_scarlett_master.exe" ]]; then
    GAME_EXE="$GAME_INPUT/game_scarlett_master.exe"
  elif [[ -f "$GAME_INPUT/game/game_scarlett_master.exe" ]]; then
    GAME_EXE="$GAME_INPUT/game/game_scarlett_master.exe"
  else
    printf 'error: could not find game_scarlett_master.exe inside directory "%s".\n' "$GAME_INPUT" >&2
    exit 1
  fi
else
  GAME_EXE="$GAME_INPUT"
fi

if [[ ! -f "$GAME_EXE" ]]; then
  printf 'error: game executable not found: %s\n' "$GAME_EXE" >&2
  exit 1
fi
GAME_EXE="$(ocean_bay_abspath "$GAME_EXE")"
GAME_DIR="$(dirname "$GAME_EXE")"

OCEAN_BAY_EXE="$REPO_ROOT/target/x86_64-pc-windows-msvc/$PROFILE/ocean-bay.exe"
if [[ ! -f "$OCEAN_BAY_EXE" && -f "$REPO_ROOT/bin/ocean-bay.exe" ]]; then
  # Release package layout: prebuilt binary beside the linux/ folder.
  OCEAN_BAY_EXE="$REPO_ROOT/bin/ocean-bay.exe"
fi
if [[ ! -f "$OCEAN_BAY_EXE" ]]; then
  printf 'error: ocean-bay.exe not found at %s\n' "$OCEAN_BAY_EXE" >&2
  printf 'Build it first with: %s/build.sh%s, or use a release package (bin/ocean-bay.exe).\n' "$SCRIPT_DIR" "$([[ "$PROFILE" == "release" ]] || printf ' --%s' "$PROFILE")" >&2
  exit 1
fi

PROTON_DIR="$(ocean_bay_find_proton || true)"
if [[ -z "$PROTON_DIR" ]]; then
  printf 'error: no Steam Proton installation found. Set PROTONPATH=/path/to/proton.\n' >&2
  exit 1
fi

if [[ ! -f "$WINEPREFIX/pfx/system.reg" ]]; then
  printf 'warning: Proton prefix %s is not initialized yet; run %s/setup.sh first for best results.\n' "$WINEPREFIX" "$SCRIPT_DIR" >&2
elif ocean_bay_has_old_d3dcompiler; then
  printf 'warning: d3dcompiler_47.dll is an outdated 2013 version; run %s/setup.sh to update it for host ray tracing.\n' "$SCRIPT_DIR" >&2
elif ! ocean_bay_has_native_d3dcompiler; then
  printf 'warning: native d3dcompiler_47.dll is not installed in %s/pfx; host ray tracing will stay disabled until %s/setup.sh runs.\n' "$WINEPREFIX" "$SCRIPT_DIR" >&2
fi

if [[ -n "${OCEAN_BAY_RESOLUTION:-}" ]]; then
  printf 'warning: OCEAN_BAY_RESOLUTION=%s is set; Xbox Series X builds allocate a fixed 64 MiB 4K backbuffer arena and can assert on lower resolutions.\n' "$OCEAN_BAY_RESOLUTION" >&2
fi

GPU_VENDOR="$(ocean_bay_detect_gpu)"
CPUS="$(nproc 2>/dev/null || echo 8)"
PRELOAD_DEFAULT="$(( (CPUS * 3) / 4 ))"
[[ "$PRELOAD_DEFAULT" -lt 4 ]] && PRELOAD_DEFAULT=4
[[ "$PRELOAD_DEFAULT" -gt 18 ]] && PRELOAD_DEFAULT=18

DSTORAGE_DEFAULT="$(( (CPUS * 2) / 3 ))"
[[ "$DSTORAGE_DEFAULT" -lt 4 ]] && DSTORAGE_DEFAULT=4
[[ "$DSTORAGE_DEFAULT" -gt 16 ]] && DSTORAGE_DEFAULT=16

export GAMEID="${GAMEID:-umu-default}"
export PROTONPATH="$PROTON_DIR"
# When OCEAN_BAY_PIPELINE_BLOBS=0 (#732 RADV/RDNA2 workaround), avoid forcing
# vkd3d-proton's pipeline_library_app_cache unless the user set VKD3D_CONFIG.
_blobs_lower="${OCEAN_BAY_PIPELINE_BLOBS:-1}"
_blobs_lower="${_blobs_lower,,}"
if [[ "$_blobs_lower" != "0" && "$_blobs_lower" != "off" ]]; then
  export VKD3D_CONFIG="${VKD3D_CONFIG:-pipeline_library_app_cache}"
fi

export OCEAN_BAY_CACHE_DIR="${OCEAN_BAY_CACHE_DIR:-$(ocean_bay_to_wine_path "$OCEAN_BAY_LINUX_CACHE")}"
export OCEAN_BAY_DATA_DIR="${OCEAN_BAY_DATA_DIR:-$(ocean_bay_to_wine_path "$OCEAN_BAY_LINUX_DATA/data")}"

SHADER_REPLACE_DIR="$REPO_ROOT/target/shader-replace"
if [[ ! -d "$SHADER_REPLACE_DIR" && -d "$REPO_ROOT/bin/shader-replace" ]]; then
  # Release package layout.
  SHADER_REPLACE_DIR="$REPO_ROOT/bin/shader-replace"
fi
if [[ -d "$SHADER_REPLACE_DIR" && -z "${OCEAN_BAY_SHADER_REPLACE:-}" ]]; then
  export OCEAN_BAY_SHADER_REPLACE
  OCEAN_BAY_SHADER_REPLACE="$(ocean_bay_to_wine_path "$SHADER_REPLACE_DIR")"
fi

export OCEAN_BAY_FRAME_RATE="${OCEAN_BAY_FRAME_RATE:-60}"
# Leave OCEAN_BAY_PRELOAD_THREADS unset unless the user chose one so ocean-bay's
# RAM- and UMA-aware worker cap protects 16 GB systems and handhelds (#456, #755).
export OCEAN_BAY_DSTORAGE_WORKERS="${OCEAN_BAY_DSTORAGE_WORKERS:-$DSTORAGE_DEFAULT}"
export OCEAN_BAY_DSTORAGE_STAGING_MB="${OCEAN_BAY_DSTORAGE_STAGING_MB:-128}"
export OCEAN_BAY_DSTORAGE_CACHE_GB="${OCEAN_BAY_DSTORAGE_CACHE_GB:-64}"

dlss_symlinks=()
case "$GPU_VENDOR" in
  nvidia)
    export PROTON_FORCE_NVAPI="${PROTON_FORCE_NVAPI:-1}"
    export VKD3D_FILTER_DEVICE_NAME="${VKD3D_FILTER_DEVICE_NAME:-NVIDIA}"
    export DXVK_FILTER_DEVICE_NAME="${DXVK_FILTER_DEVICE_NAME:-NVIDIA}"
    export __GL_SHADER_DISK_CACHE="${__GL_SHADER_DISK_CACHE:-1}"
    export __GL_SHADER_DISK_CACHE_SKIP_CLEANUP="${__GL_SHADER_DISK_CACHE_SKIP_CLEANUP:-1}"
    export __GL_SHADER_DISK_CACHE_PATH="${__GL_SHADER_DISK_CACHE_PATH:-$OCEAN_BAY_LINUX_CACHE/gl-shader-cache}"

    if [[ -e "$OCEAN_BAY_LINUX_DLSS_DIR/nvngx_dlss.dll" ]]; then
      export OCEAN_BAY_DLSS_PATH="${OCEAN_BAY_DLSS_PATH:-$(ocean_bay_to_wine_path "$OCEAN_BAY_LINUX_DLSS_DIR")}"
      export OCEAN_BAY_UPSCALER="${OCEAN_BAY_UPSCALER:-dlss}"
      export OCEAN_BAY_UPSCALER_SCALE="${OCEAN_BAY_UPSCALER_SCALE:-balanced}"
      export OCEAN_BAY_REFLEX="${OCEAN_BAY_REFLEX:-boost}"
      dlss_symlinks+=("$OCEAN_BAY_LINUX_DLSS_DIR/nvngx_dlss.dll")
      if [[ -e "$OCEAN_BAY_LINUX_DLSS_DIR/nvngx_dlssg.dll" ]]; then
        export OCEAN_BAY_FRAME_GENERATION="${OCEAN_BAY_FRAME_GENERATION:-2x}"
        export OCEAN_BAY_FRAME_GENERATOR="${OCEAN_BAY_FRAME_GENERATOR:-dlss}"
        dlss_symlinks+=("$OCEAN_BAY_LINUX_DLSS_DIR/nvngx_dlssg.dll")
      fi
      if [[ -e "$OCEAN_BAY_LINUX_DLSS_DIR/nvngx_dlssd.dll" ]]; then
        dlss_symlinks+=("$OCEAN_BAY_LINUX_DLSS_DIR/nvngx_dlssd.dll")
      fi
    fi
    ;;
  amd)
    export AMD_VULKAN_ICD="${AMD_VULKAN_ICD:-RADV}"
    # The glass prepass is left out for AMD's Windows compiler (amdxc64), which
    # RADV is not: keep it.
    export OCEAN_BAY_AMD_GLASS_PREPASS="${OCEAN_BAY_AMD_GLASS_PREPASS:-1}"
    # FSR 4 in place of FSR 3.1, when this Proton can (ocean_bay_proton_has_fsr4).
    if ocean_bay_proton_has_fsr4 "$PROTON_DIR"; then
      export PROTON_FSR4_UPGRADE="${PROTON_FSR4_UPGRADE:-1}"
    fi
    if [[ -z "${OCEAN_BAY_FSR_PATH:-}" && -f "$OCEAN_BAY_LINUX_FSR_DIR/amd_fidelityfx_loader_dx12.dll" ]]; then
      OCEAN_BAY_FSR_PATH="$(ocean_bay_to_wine_path "$OCEAN_BAY_LINUX_FSR_DIR")"
      export OCEAN_BAY_FSR_PATH
    elif [[ -z "${OCEAN_BAY_FSR_PATH:-}" && -f "$REPO_ROOT/bin/fsr/amd_fidelityfx_loader_dx12.dll" ]]; then
      # Release package: the DLLs it ships.
      OCEAN_BAY_FSR_PATH="$(ocean_bay_to_wine_path "$REPO_ROOT/bin/fsr")"
      export OCEAN_BAY_FSR_PATH
    fi
    if [[ "${OCEAN_BAY_RADV_TRANSFER_QUEUE:-0}" == "1" ]]; then
      case ",${RADV_EXPERIMENTAL:-}," in
        *,transfer_queue,*) ;;
        ,,) export RADV_EXPERIMENTAL="transfer_queue" ;;
        *) export RADV_EXPERIMENTAL="${RADV_EXPERIMENTAL},transfer_queue" ;;
      esac
    fi
    if [[ -n "${OCEAN_BAY_FSR_PATH:-}" ]]; then
      export OCEAN_BAY_UPSCALER="${OCEAN_BAY_UPSCALER:-fsr}"
      export OCEAN_BAY_UPSCALER_SCALE="${OCEAN_BAY_UPSCALER_SCALE:-balanced}"
    fi
    ;;
esac

PV_RW="$(ocean_bay_collect_pv_paths \
  "$REPO_ROOT" \
  "$GAME_DIR" \
  "$OCEAN_BAY_LINUX_DATA" \
  "$OCEAN_BAY_LINUX_CACHE" \
  "$WINEPREFIX" \
  "$OCEAN_BAY_LINUX_DLSS_DIR" \
  "${dlss_symlinks[@]}")"
if [[ -n "$PV_RW" ]]; then
  export PRESSURE_VESSEL_FILESYSTEMS_RW="$PV_RW"
fi

OCEAN_BAY_EXE_WIN="$(ocean_bay_to_wine_path "$OCEAN_BAY_EXE")"
GAME_EXE_WIN="$(ocean_bay_to_wine_path "$GAME_EXE")"
LOG_WIN="$(ocean_bay_to_wine_path "$OCEAN_BAY_LINUX_LOG")"

RUN_ARGS=("run" "$GAME_EXE_WIN")
if [[ "$DRY_RUN" -eq 0 ]]; then
  RUN_ARGS+=("--execute")
fi
RUN_ARGS+=("${PASS_ARGS[@]}")

if [[ "$PRINT_ENV" -eq 1 ]]; then
  cat <<EOF
GPU vendor:                   $GPU_VENDOR
PROTONPATH:                   $PROTONPATH
WINEPREFIX:                   $WINEPREFIX
OCEAN_BAY_LINUX_DATA:              $OCEAN_BAY_LINUX_DATA
OCEAN_BAY_LINUX_CACHE:             $OCEAN_BAY_LINUX_CACHE
PRESSURE_VESSEL_FILESYSTEMS_RW=${PRESSURE_VESSEL_FILESYSTEMS_RW:-}
OCEAN_BAY_CACHE_DIR:               $OCEAN_BAY_CACHE_DIR
OCEAN_BAY_DATA_DIR:                $OCEAN_BAY_DATA_DIR
OCEAN_BAY_SHADER_REPLACE:          ${OCEAN_BAY_SHADER_REPLACE:-}
OCEAN_BAY_DLSS_PATH:               ${OCEAN_BAY_DLSS_PATH:-}
OCEAN_BAY_UPSCALER:                ${OCEAN_BAY_UPSCALER:-}
OCEAN_BAY_UPSCALER_SCALE:          ${OCEAN_BAY_UPSCALER_SCALE:-}
OCEAN_BAY_FRAME_GENERATION:        ${OCEAN_BAY_FRAME_GENERATION:-}
OCEAN_BAY_FRAME_GENERATOR:         ${OCEAN_BAY_FRAME_GENERATOR:-}
OCEAN_BAY_REFLEX:                  ${OCEAN_BAY_REFLEX:-}
OCEAN_BAY_DISPLAY_MODE:            ${OCEAN_BAY_DISPLAY_MODE:-}
OCEAN_BAY_PRELOAD_THREADS:         ${OCEAN_BAY_PRELOAD_THREADS:-}
OCEAN_BAY_DSTORAGE_WORKERS:        ${OCEAN_BAY_DSTORAGE_WORKERS:-}
OCEAN_BAY_EXE_WIN:                 $OCEAN_BAY_EXE_WIN
GAME_EXE_WIN:                 $GAME_EXE_WIN
LOG_WIN:                      $LOG_WIN
EOF
  exit 0
fi

mkdir -p "$(dirname "$OCEAN_BAY_LINUX_LOG")" "$OCEAN_BAY_LINUX_DATA/data" "$OCEAN_BAY_LINUX_CACHE/gl-shader-cache"
: > "$OCEAN_BAY_LINUX_LOG"

BATCH_ARGS=()
for arg in "${RUN_ARGS[@]}"; do
  # Quote any argument that contains spaces for cmd.exe.
  if [[ "$arg" == *[[:space:]]* ]]; then
    BATCH_ARGS+=("\"$arg\"")
  else
    BATCH_ARGS+=("$arg")
  fi
done

BATCH_FILE="$(mktemp -p "$OCEAN_BAY_LINUX_CACHE" ocean-bay-launch.XXXXXX.cmd)"
BATCH_WIN="$(ocean_bay_to_wine_path "$BATCH_FILE")"

cat > "$BATCH_FILE" <<EOF
@echo off
"$OCEAN_BAY_EXE_WIN" ${BATCH_ARGS[*]} > "$LOG_WIN" 2>&1
set OCEAN_BAY_RC=%ERRORLEVEL%
echo [ocean-bay exited with code %OCEAN_BAY_RC%] >> "$LOG_WIN"
exit /b %OCEAN_BAY_RC%
EOF

TAIL_PID=""
cleanup() {
  if [[ -n "$TAIL_PID" ]]; then
    kill "$TAIL_PID" 2>/dev/null || true
    wait "$TAIL_PID" 2>/dev/null || true
  fi
  rm -f "$BATCH_FILE"
}
trap cleanup EXIT

if [[ "$NO_TAIL" -eq 0 ]]; then
  tail -n +1 -f "$OCEAN_BAY_LINUX_LOG" &
  TAIL_PID=$!
fi

set +e
umu-run cmd /c "$BATCH_WIN"
UMU_RC=$?
set -e

sleep 0.2
OCEAN_BAY_RC="$(sed -n 's/^\[ocean-bay exited with code \([0-9-]*\)\].*/\1/p' "$OCEAN_BAY_LINUX_LOG" | tail -n 1 | tr -d '\r')"

if [[ "$UMU_RC" -ne 0 ]]; then
  exit "$UMU_RC"
fi
if [[ -n "$OCEAN_BAY_RC" && "$OCEAN_BAY_RC" -ne 0 ]]; then
  exit "$OCEAN_BAY_RC"
fi
