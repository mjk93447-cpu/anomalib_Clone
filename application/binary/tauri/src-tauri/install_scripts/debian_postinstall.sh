#!/bin/sh
# Ensures pyinstaller's "_internal" folder is next to the backend binary.
set -e

find_first_existing_dir() {
    for candidate in "$@"; do
        if [ -d "$candidate" ]; then
            echo "$candidate"
            return 0
        fi
    done
    return 1
}

find_first_existing_file() {
    for candidate in "$@"; do
        if [ -f "$candidate" ]; then
            echo "$candidate"
            return 0
        fi
    done
    return 1
}

if [ "$1" = "configure" ]; then
    # Tauri can place resources in different locations depending on package layout.
    SOURCE_DIR="$(find_first_existing_dir \
        "/usr/lib/Geti Inspect/_up_/_up_/sidecar/dist/geti-inspect-backend/_internal" \
        "/usr/lib/Geti Inspect/resources/_internal" \
        "/usr/lib/Geti Inspect/_internal" \
    )" || true

    BACKEND_PATH="$(find_first_existing_file \
        "/usr/lib/Geti Inspect/resources/geti-inspect-backend" \
        "/usr/lib/Geti Inspect/geti-inspect-backend" \
        "/usr/bin/geti-inspect-backend" \
    )" || true

    if [ -z "$SOURCE_DIR" ]; then
        echo "Warning: Could not find backend _internal resource directory."
    elif [ -z "$BACKEND_PATH" ]; then
        echo "Warning: Could not find backend binary to link _internal next to it."
    else
        TARGET_DIR="$(dirname "$BACKEND_PATH")/_internal"
        if [ "$SOURCE_DIR" != "$TARGET_DIR" ]; then
            echo "Linking $SOURCE_DIR to $TARGET_DIR for backend support..."
            ln -snf "$SOURCE_DIR" "$TARGET_DIR"
        fi
    fi
fi

exit 0