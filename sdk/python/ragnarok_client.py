# Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
# Proprietary software — see LICENSE in the repository root.
# https://zyvor.dev · info@zyvor.dev

"""Minimal Ragnarok REST client (Track 5)."""

from __future__ import annotations

import json
import urllib.error
import urllib.request
from typing import Any, Optional


class RagnarokClient:
    def __init__(self, base_url: str, token: Optional[str] = None) -> None:
        self.base_url = base_url.rstrip("/")
        self.token = token

    def _request(
        self,
        method: str,
        path: str,
        body: Optional[dict[str, Any]] = None,
    ) -> Any:
        url = f"{self.base_url}{path}"
        data = None
        headers = {"Content-Type": "application/json"}
        if self.token:
            headers["Authorization"] = f"Bearer {self.token}"
        if body is not None:
            data = json.dumps(body).encode()
        req = urllib.request.Request(url, data=data, headers=headers, method=method)
        try:
            with urllib.request.urlopen(req, timeout=30) as resp:
                return json.loads(resp.read().decode())
        except urllib.error.HTTPError as e:
            raise RuntimeError(f"Ragnarok API {e.code}: {e.read().decode()}") from e

    def health(self) -> dict[str, Any]:
        return self._request("GET", "/health")

    def login(
        self, username: str, password: str, mfa_code: Optional[str] = None
    ) -> dict[str, Any]:
        body: dict[str, Any] = {"username": username, "password": password}
        if mfa_code:
            body["mfa_code"] = mfa_code
        return self._request("POST", "/api/v1/auth/login", body)

    def list_sessions(self, username: Optional[str] = None) -> Any:
        path = "/api/v1/auth/sessions"
        if username:
            path += f"?username={username}"
        return self._request("GET", path)

    def mfa_status(self) -> dict[str, Any]:
        return self._request("GET", "/api/v1/auth/mfa/status")

    def list_namespaces(self) -> dict[str, Any]:
        return self._request("GET", "/api/v1/namespaces")

    def security_settings(self) -> dict[str, Any]:
        return self._request("GET", "/api/v1/settings/security")

    def list_vms(self, limit: int = 20) -> Any:
        return self._request("GET", f"/api/v1/vms?limit={limit}")

    def permission_matrix(self) -> dict[str, Any]:
        return self._request("GET", "/api/v1/rbac/matrix")

    def my_permissions(self) -> dict[str, Any]:
        return self._request("GET", "/api/v1/auth/permissions")

    def cluster_metrics(self) -> dict[str, Any]:
        return self._request("GET", "/api/v1/metrics/cluster")
