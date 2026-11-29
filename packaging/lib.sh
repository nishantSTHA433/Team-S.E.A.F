# Shared by build-matrix.sh. Detects the known reasons an AppImage target cannot be
# built here, and names the reason a failed build stopped, so the default run can
# report a target and move on to the next instead of aborting the whole matrix.

# Print why this target cannot be attempted and return 1, or return 0 to build it.
# Usage: preflight RELEASE ARCH BUILDER_TAG PROJECT_ROOT
preflight() {
    local release=$1 arch=$2 tag=$3 root=$4 host
    host=$(uname -m)
    if [[ $(uname -s) != Linux ]]; then
        echo "this machine is not Linux; AppImages must be built on Linux (for example the Fedora VM)"
        return 1
    fi
    if [[ $host != aarch64 && $host != x86_64 ]]; then
        echo "unsupported build machine architecture: $host"
        return 1
    fi
    if ! command -v podman >/dev/null; then
        echo "Podman is not installed (sudo dnf install podman)"
        return 1
    fi
    if [[ $arch != "$host" ]]; then
        # LCARS_BINFMT_DIR exists only so tests can simulate a machine without emulation.
        local handler="${LCARS_BINFMT_DIR:-/proc/sys/fs/binfmt_misc}/qemu-$arch"
        if [[ ! -r $handler ]] || ! grep -qx enabled "$handler"; then
            echo "no QEMU emulation for $arch is registered on this $host machine (sudo dnf install qemu-user-static, then restart systemd-binfmt)"
            return 1
        fi
        if ! grep -qE '^flags:.*F' "$handler"; then
            echo "the QEMU $arch handler lacks the F flag that containers need (reinstall qemu-user-static)"
            return 1
        fi
    fi
    local free_kb
    free_kb=$(df --output=avail -k "$root" | tail -1)
    if (( free_kb < 5 * 1024 * 1024 )); then
        echo "less than 5 GB free on $(df --output=target "$root" | tail -1)"
        return 1
    fi
    if ! getent hosts registry.fedoraproject.org >/dev/null 2>&1 && ! podman image exists "$tag"; then
        echo "no network access, and no cached Fedora $release builder image to work offline from"
        return 1
    fi
    return 0
}

# Print a one-line reason for a failed build, from its log.
# Usage: classify_failure LOGFILE ARCH
classify_failure() {
    local log=$1 arch=$2 detail
    if grep -qE "Could not resolve host|Couldn't resolve host|Temporary failure in name resolution|Network is unreachable|Failed to download metadata|Cannot download|urlopen error|Connection timed out|failed to download from" "$log"; then
        echo "network access failed while downloading packages, Rust crates or AppImage tools"
    elif grep -q "No space left on device" "$log"; then
        echo "ran out of disk space"
    elif grep -qE "Upstream (appimagetool|runtime) changed" "$log"; then
        echo "an upstream AppImage tool changed; review it and update the pins in packaging/tools.json"
    elif grep -qE "BlockingIOError|Resource temporarily unavailable" "$log"; then
        echo "another build of this same target is already running"
    elif grep -qiE "exec format error" "$log"; then
        echo "CPU emulation for $arch could not run a build program"
    elif grep -qE "No match for argument|Unable to find a match" "$log"; then
        echo "a required Fedora package is not available for this release"
    elif grep -qE "^error(\[E[0-9]+\])?: " "$log"; then
        echo "the Rust source failed to compile: $(grep -m1 -E '^error(\[E[0-9]+\])?: ' "$log" | cut -c1-160)"
    elif grep -qE "No LCARS application window appeared|Application exited after mapping|AssertionError" "$log"; then
        echo "the finished image failed its GUI smoke test"
    elif detail=$(grep -oE "RuntimeError: .*" "$log" | tail -1) && [[ -n $detail ]]; then
        echo "a packaging check failed: ${detail#RuntimeError: }"
    else
        echo "unrecognised failure; see the last lines of the log"
    fi
}
