#!/usr/bin/env bash
set -euo pipefail
script_dir="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd -P)"
tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT
mkdir -p "$tmp/bin" "$tmp/proton" "$tmp/package with spaces"
touch "$tmp/proton/proton" "$tmp/package with spaces/OceanBay.exe"
cat > "$tmp/bin/umu-run" <<'EOF'
#!/usr/bin/env bash
printf '%s\n' "$GAMEID" "$PWD" "$@" > "$TEST_OUTPUT"
EOF
chmod +x "$tmp/bin/umu-run"
export PATH="$tmp/bin:$PATH" PROTONPATH="$tmp/proton" WINEPREFIX="$tmp/prefix"
export OCEANBAY_LAUNCHER="$tmp/package with spaces/OceanBay.exe" TEST_OUTPUT="$tmp/output"
bash "$script_dir/run-launcher.sh" 'argument with spaces'
mapfile -t lines < "$TEST_OUTPUT"
[[ ${lines[0]} == umu-default && ${lines[1]} == "$tmp/package with spaces" ]]
[[ ${lines[2]} == "$OCEANBAY_LAUNCHER" && ${lines[3]} == 'argument with spaces' ]]
if WINEPREFIX= bash "$script_dir/run-launcher.sh" >/dev/null 2>&1; then
    printf '%s\n' 'Missing prefix was accepted.' >&2
    exit 1
fi
printf '%s\n' 'Launcher wrapper checks passed.'
