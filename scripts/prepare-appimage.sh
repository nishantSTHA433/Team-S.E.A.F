#!/usr/bin/env bash
# Explicit distribution command; Cargo never invokes this script.
set -uo pipefail
root=$(cd "$(dirname "$0")/.." && pwd)

# Build each requested Fedora baseline in turn, keep going past targets that
# cannot be built, then print one summary of what was built, skipped or failed.
build_baselines() {
    local summary status=0
    summary=$(mktemp)
    for release in "$@"; do
        LCARS_FEDORA_RELEASE=$release LCARS_SUMMARY=$summary bash "$root/packaging/build-matrix.sh" || status=1
    done
    echo
    echo "===== AppImage summary ====="
    cat "$summary"
    echo "$(grep -c '^BUILT' "$summary") of $(wc -l < "$summary") images built; outputs are in dist/."
    rm -f "$summary"
    return "$status"
}

case "${1:-}" in
  ''|--everything) build_baselines 42 38 ;;
  --all) build_baselines 42 ;;
  --legacy) build_baselines 38 ;;
  --native) exec python3 "$root/packaging/prepare.py" ;;
  --help|-h) printf '%s\n' \
      'Usage: scripts/prepare-appimage.sh [--everything|--all|--legacy|--native]' \
      'Default (no option, same as --everything): try all four images, Fedora 42 then Fedora 38,' \
      '  each for aarch64 and x86_64. A target that cannot be built is reported with the reason' \
      '  and the next one still runs. Exit status is 0 only if all of them were built.' \
      '--all: Fedora 42 pair only (for Fedora 42 or newer).' \
      '--legacy: Fedora 38 pair only (for older systems; names carry -fedora38-).' \
      '--native: build only for this machine and its own glibc baseline, without containers.' \
      'Needs Linux, Podman, network access (or cached builders) and QEMU emulation for the other' \
      'architecture. Output: dist/LCARS-Console-VERSION[-fedora38]-ARCH.AppImage, replaced atomically.' ;;
  *) echo 'Unknown option; use --help' >&2; exit 2 ;;
esac
