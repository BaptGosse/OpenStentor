# Sourced by the other scripts of this folder, in a BSD virtual machine: where the tools of the
# packages are, how much memory a process may take, and where the build may write.

for dir in /usr/local/bin /usr/local/sbin /usr/pkg/bin /usr/pkg/sbin /usr/X11R6/bin /usr/X11R7/bin; do
    case ":$PATH:" in
        *":$dir:"*) ;;
        *) PATH=$PATH:$dir ;;
    esac
done
export PATH

if [ -f "$HOME/.cargo/env" ]; then
    . "$HOME/.cargo/env"
fi

ulimit -d "$(ulimit -H -d)" 2> /dev/null || true
ulimit -s "$(ulimit -H -s)" 2> /dev/null || true
ulimit -n "$(ulimit -H -n)" 2> /dev/null || true

# Prints the folder of the filesystem with the most room among those a build may use.
big_dir() {
    best=""
    best_kb=0
    for dir in /home /usr/local /usr /var /tmp /root "$HOME"; do
        if [ -d "$dir" ] && [ -w "$dir" ]; then
            kb=$(df -Pk "$dir" | awk 'NR == 2 { print $4 }')
            if [ "${kb:-0}" -gt "$best_kb" ]; then
                best=$dir
                best_kb=$kb
            fi
        fi
    done
    echo "${best:?no writable folder with free room}"
}
