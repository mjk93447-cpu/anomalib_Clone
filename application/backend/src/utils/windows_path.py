# Copyright (C) 2026 Intel Corporation
# SPDX-License-Identifier: Apache-2.0

"""Windows path utilities to work around junction-related issues.

Note: This is a workaround as Windows has a lot of issues with latest being a symlink.

On Windows, paths containing a ``latest`` junction (from anomalib's
create_versioned_dir) can raise WinError 448 (untrusted mount point) when
traversed. This module provides a resolver that replaces ``latest`` with the
actual version directory (e.g. v0, v1) so downstream code never traverses
the junction.
"""

import re
import sys
from pathlib import Path


def resolve_latest_to_version(path: str | Path) -> Path:
    """Resolve a path by replacing ``latest`` junction with the actual version dir.

    On Windows, anomalib creates a ``latest`` junction pointing to version dirs
    (v0, v1, ...). Traversing that junction can raise WinError 448. This
    function replaces ``latest`` with the highest version dir by inspecting
    the filesystem, avoiding the need to traverse the junction.

    On non-Windows platforms, returns the path unchanged (junctions are
    Unix symlinks which don't have this issue).

    Args:
        path: Path that may contain ``latest`` as a component
            (e.g. .../latest/weights/lightning/model.ckpt).

    Returns:
        Path with ``latest`` replaced by the actual version (e.g. v0, v1),
        or the original path if no ``latest`` component or on non-Windows.
    """
    path = Path(path)
    if sys.platform != "win32":
        return path

    parts = list(path.parts)
    if "latest" not in parts:
        return path

    idx = parts.index("latest")
    parent = Path(*parts[:idx])
    version_pattern = re.compile(r"^v(\d+)$")
    versions: list[int] = []

    try:
        for child in parent.iterdir():
            match = version_pattern.match(child.name)
            if child.is_dir() and match:
                versions.append(int(match.group(1)))
    except OSError:
        return path

    if versions:
        parts[idx] = f"v{max(versions)}"
        return Path(*parts)

    return path
