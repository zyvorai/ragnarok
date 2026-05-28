# Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.

from __future__ import annotations

import json
import subprocess
from typing import Any


def kubectl_apply(manifest: dict[str, Any], kubeconfig: str | None = None) -> tuple[int, str, str]:
    cmd = ["kubectl", "apply", "-f", "-"]
    if kubeconfig:
        cmd.extend(["--kubeconfig", kubeconfig])
    proc = subprocess.run(
        cmd,
        input=json.dumps(manifest),
        text=True,
        capture_output=True,
        check=False,
    )
    return proc.returncode, proc.stdout, proc.stderr


def kubectl_delete(
    kind: str,
    name: str,
    kubeconfig: str | None = None,
    namespace: str | None = None,
) -> tuple[int, str, str]:
    cmd = ["kubectl", "delete", kind, name, "--ignore-not-found=true"]
    if kubeconfig:
        cmd.extend(["--kubeconfig", kubeconfig])
    if namespace:
        cmd.extend(["-n", namespace])
    proc = subprocess.run(cmd, text=True, capture_output=True, check=False)
    return proc.returncode, proc.stdout, proc.stderr
