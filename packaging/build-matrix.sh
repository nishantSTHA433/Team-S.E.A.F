#!/usr/bin/env bash
# Build one Fedora baseline for aarch64 then x86_64, sequentially to bound VM memory.
# Each architecture gets its own container and Cargo target; no foreign binary is
# relabelled as another ISA. A target that cannot be built is reported with its
# reason and the next target still runs. Exit status is 0 only if both built.
set -uo pipefail
root=$(cd "$(dirname "$0")/.." && pwd)
source "$root/packaging/lib.sh"
release=${LCARS_FEDORA_RELEASE:-42}
[[ $release =~ ^[0-9]+$ ]] || { echo "Invalid LCARS_FEDORA_RELEASE: $release" >&2; exit 2; }
# The default baseline keeps its original filenames and cache paths; any other
# baseline is labelled, and gets its own Cargo target so no binary linked against
# a newer glibc is reused.
if [[ $release == 42 ]]; then label=''; else label="fedora$release"; fi
refresh=()
if [[ ${LCARS_REFRESH_BUILDER:-0} == 1 ]]; then refresh=(--no-cache --pull=always); fi
mkdir -p "$root/dist" "$root/target/appimage-logs"
problems=0

# One summary line per target; also appended to LCARS_SUMMARY when the caller
# collects results across baselines.
record() {
    printf '%s\n' "$1"
    if [[ -n ${LCARS_SUMMARY:-} ]]; then printf '%s\n' "$1" >> "$LCARS_SUMMARY"; fi
}

for arch in aarch64 x86_64; do
    case "$arch" in aarch64) oci=arm64 ;; x86_64) oci=amd64 ;; esac
    target="Fedora $release $arch"
    tag="localhost/lcars-appimage-builder:fedora$release-$arch"
    log="$root/target/appimage-logs/fedora$release-$arch.log"
    if ! reason=$(preflight "$release" "$arch" "$tag" "$root"); then
        record "SKIPPED  $target: $reason"
        problems=$((problems + 1))
        continue
    fi
    echo "=== Building $target (full log: ${log#"$root"/}) ==="
    # Overlay only target, preserving host cargo run output and incremental state.
    cache="$root/target/appimage-matrix/${label:+$label-}$arch"
    if (
        set -e
        podman build "${refresh[@]}" --arch "$oci" --build-arg FEDORA_RELEASE="$release" -t "$tag" -f "$root/packaging/Containerfile" "$root/packaging"
        mkdir -p "$cache" "$root/target/appimage-toolchains/$arch" "$root/target/appimage-registry/$arch"
        podman run --rm --arch "$oci" --security-opt label=disable \
            -e LCARS_APPIMAGE_LABEL="$label" \
            -v "$root:/src" \
            -v "$cache:/src/target" \
            -v "$root/target/appimage-toolchains/$arch:/root/.rustup" \
            -v "$root/target/appimage-registry/$arch:/root/.cargo/registry" \
            "$tag" bash -c 'export CARGO_BUILD_JOBS=2; scripts/prepare-appimage.sh --native'
    ) 2>&1 | tee "$log"; then
        made=$(grep -oE '^READY /src/dist/.*' "$log" | tail -1)
        record "BUILT    $target: dist/${made##*/}"
    else
        record "FAILED   $target: $(classify_failure "$log" "$arch") (log: ${log#"$root"/})"
        problems=$((problems + 1))
    fi
done
(( problems == 0 ))
