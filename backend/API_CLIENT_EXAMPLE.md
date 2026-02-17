# KubeVM Studio Backend - API Client Examples

This document provides practical examples for integrating with the KubeVM Studio Backend API in various programming languages.

---

## Table of Contents

- [Authentication](#authentication)
- [Python Client](#python-client)
- [JavaScript/Node.js Client](#javascriptnodejs-client)
- [Go Client](#go-client)
- [cURL Examples](#curl-examples)
- [WebSocket Console](#websocket-console)

---

## Authentication

All API requests (except `/health` and `/ready`) require JWT authentication.

### Flow
1. POST to `/api/v1/auth/login` with credentials
2. Receive `access_token` (1 hour) and `refresh_token` (7 days)
3. Include `Authorization: Bearer <access_token>` in subsequent requests
4. Refresh token before expiry using `/api/v1/auth/refresh`

---

## Python Client

### Installation
```bash
pip install requests websocket-client
```

### Complete Example

```python
#!/usr/bin/env python3
"""KubeVM Studio Backend - Python Client Example"""

import requests
import json
from typing import Optional, Dict, Any

class KubeVMClient:
    """Python client for KubeVM Studio Backend API"""

    def __init__(self, base_url: str = "http://localhost:8080"):
        self.base_url = base_url
        self.access_token: Optional[str] = None
        self.refresh_token: Optional[str] = None

    def login(self, username: str, password: str) -> bool:
        """Authenticate and get tokens"""
        url = f"{self.base_url}/api/v1/auth/login"
        data = {"username": username, "password": password}

        response = requests.post(url, json=data)
        if response.status_code == 200:
            result = response.json()
            self.access_token = result["token"]
            self.refresh_token = result.get("refresh_token")
            print(f"✓ Logged in as {result.get('user', username)}")
            return True
        else:
            print(f"✗ Login failed: {response.status_code}")
            return False

    def _headers(self) -> Dict[str, str]:
        """Get headers with auth token"""
        headers = {"Content-Type": "application/json"}
        if self.access_token:
            headers["Authorization"] = f"Bearer {self.access_token}"
        return headers

    def list_vms(self) -> list:
        """List all VMs"""
        url = f"{self.base_url}/api/v1/vms"
        response = requests.get(url, headers=self._headers())

        if response.status_code == 200:
            data = response.json()
            return data.get("vms", [])
        else:
            print(f"✗ Failed to list VMs: {response.status_code}")
            return []

    def create_vm(self, name: str, cpu: int, memory: str,
                  disk: str, image: str) -> Optional[Dict]:
        """Create a new VM"""
        url = f"{self.base_url}/api/v1/vms"
        data = {
            "name": name,
            "cpu": cpu,
            "memory": memory,
            "disk": disk,
            "image": image
        }

        response = requests.post(url, json=data, headers=self._headers())
        if response.status_code == 200:
            vm = response.json()
            print(f"✓ Created VM: {vm['name']}")
            return vm
        else:
            print(f"✗ Failed to create VM: {response.status_code}")
            return None

    def get_vm(self, vm_id: str) -> Optional[Dict]:
        """Get VM details"""
        url = f"{self.base_url}/api/v1/vms/{vm_id}"
        response = requests.get(url, headers=self._headers())

        if response.status_code == 200:
            return response.json()
        else:
            print(f"✗ Failed to get VM: {response.status_code}")
            return None

    def start_vm(self, vm_id: str) -> bool:
        """Start a VM"""
        url = f"{self.base_url}/api/v1/vms/{vm_id}/start"
        response = requests.post(url, headers=self._headers())

        if response.status_code == 200:
            print(f"✓ Started VM: {vm_id}")
            return True
        else:
            print(f"✗ Failed to start VM: {response.status_code}")
            return False

    def stop_vm(self, vm_id: str) -> bool:
        """Stop a VM"""
        url = f"{self.base_url}/api/v1/vms/{vm_id}/stop"
        response = requests.post(url, headers=self._headers())

        if response.status_code == 200:
            print(f"✓ Stopped VM: {vm_id}")
            return True
        else:
            print(f"✗ Failed to stop VM: {response.status_code}")
            return False

    def get_vm_metrics(self, vm_id: str) -> Optional[Dict]:
        """Get VM metrics"""
        url = f"{self.base_url}/api/v1/vms/{vm_id}/metrics"
        response = requests.get(url, headers=self._headers())

        if response.status_code == 200:
            return response.json()
        else:
            print(f"✗ Failed to get metrics: {response.status_code}")
            return None

    def trigger_auto_heal(self, vm_id: str) -> bool:
        """Trigger AI auto-heal for a VM"""
        url = f"{self.base_url}/api/v1/ai/heal/{vm_id}"
        response = requests.post(url, headers=self._headers())

        if response.status_code == 200:
            result = response.json()
            print(f"✓ Auto-heal: {result.get('message')}")
            return True
        else:
            print(f"✗ Auto-heal failed: {response.status_code}")
            return False

    def get_recommendations(self, vm_id: str) -> Optional[Dict]:
        """Get AI resource recommendations"""
        url = f"{self.base_url}/api/v1/ai/recommendations/{vm_id}"
        response = requests.get(url, headers=self._headers())

        if response.status_code == 200:
            return response.json()
        else:
            print(f"✗ Failed to get recommendations: {response.status_code}")
            return None


# Example usage
if __name__ == "__main__":
    # Create client
    client = KubeVMClient("http://localhost:8080")

    # Login
    if client.login("admin", "admin"):
        # List VMs
        vms = client.list_vms()
        print(f"\nFound {len(vms)} VMs:")
        for vm in vms:
            print(f"  - {vm['name']}: {vm['status']}")

        # Create a new VM
        new_vm = client.create_vm(
            name="python-test-vm",
            cpu=2,
            memory="4Gi",
            disk="20Gi",
            image="quay.io/containerdisks/ubuntu:22.04"
        )

        if new_vm:
            vm_id = new_vm["name"]

            # Get metrics
            metrics = client.get_vm_metrics(vm_id)
            if metrics:
                print(f"\nMetrics for {vm_id}:")
                print(f"  CPU: {metrics.get('cpu_usage', 'N/A')}%")
                print(f"  Memory: {metrics.get('memory_usage', 'N/A')} bytes")

            # Get recommendations
            recommendations = client.get_recommendations(vm_id)
            if recommendations:
                print(f"\nRecommendations:")
                print(f"  {recommendations.get('message', 'N/A')}")
```

---

## JavaScript/Node.js Client

### Installation
```bash
npm install axios ws
```

### Complete Example

```javascript
// KubeVM Studio Backend - Node.js Client Example
const axios = require('axios');
const WebSocket = require('ws');

class KubeVMClient {
  constructor(baseURL = 'http://localhost:8080') {
    this.baseURL = baseURL;
    this.accessToken = null;
    this.refreshToken = null;
  }

  async login(username, password) {
    try {
      const response = await axios.post(`${this.baseURL}/api/v1/auth/login`, {
        username,
        password
      });

      this.accessToken = response.data.token;
      this.refreshToken = response.data.refresh_token;
      console.log(`✓ Logged in as ${response.data.user}`);
      return true;
    } catch (error) {
      console.error('✗ Login failed:', error.message);
      return false;
    }
  }

  getHeaders() {
    const headers = { 'Content-Type': 'application/json' };
    if (this.accessToken) {
      headers['Authorization'] = `Bearer ${this.accessToken}`;
    }
    return headers;
  }

  async listVMs() {
    try {
      const response = await axios.get(`${this.baseURL}/api/v1/vms`, {
        headers: this.getHeaders()
      });
      return response.data.vms || [];
    } catch (error) {
      console.error('✗ Failed to list VMs:', error.message);
      return [];
    }
  }

  async createVM(name, cpu, memory, disk, image) {
    try {
      const response = await axios.post(
        `${this.baseURL}/api/v1/vms`,
        { name, cpu, memory, disk, image },
        { headers: this.getHeaders() }
      );
      console.log(`✓ Created VM: ${response.data.name}`);
      return response.data;
    } catch (error) {
      console.error('✗ Failed to create VM:', error.message);
      return null;
    }
  }

  async startVM(vmId) {
    try {
      await axios.post(
        `${this.baseURL}/api/v1/vms/${vmId}/start`,
        {},
        { headers: this.getHeaders() }
      );
      console.log(`✓ Started VM: ${vmId}`);
      return true;
    } catch (error) {
      console.error('✗ Failed to start VM:', error.message);
      return false;
    }
  }

  async getVMMetrics(vmId) {
    try {
      const response = await axios.get(
        `${this.baseURL}/api/v1/vms/${vmId}/metrics`,
        { headers: this.getHeaders() }
      );
      return response.data;
    } catch (error) {
      console.error('✗ Failed to get metrics:', error.message);
      return null;
    }
  }

  connectConsole(vmId, consoleType = 'vnc') {
    const wsURL = `ws://localhost:8080/api/v1/vms/${vmId}/console?type=${consoleType}`;
    const ws = new WebSocket(wsURL);

    ws.on('open', () => {
      console.log(`✓ Console connected: ${vmId} (${consoleType})`);
    });

    ws.on('message', (data) => {
      console.log('Console data:', JSON.parse(data));
    });

    ws.on('error', (error) => {
      console.error('✗ Console error:', error.message);
    });

    ws.on('close', () => {
      console.log('Console disconnected');
    });

    return ws;
  }
}

// Example usage
(async () => {
  const client = new KubeVMClient();

  if (await client.login('admin', 'admin')) {
    // List VMs
    const vms = await client.listVMs();
    console.log(`\nFound ${vms.length} VMs:`);
    vms.forEach(vm => {
      console.log(`  - ${vm.name}: ${vm.status}`);
    });

    // Create VM
    const newVM = await client.createVM(
      'nodejs-test-vm',
      2,
      '4Gi',
      '20Gi',
      'quay.io/containerdisks/ubuntu:22.04'
    );

    if (newVM) {
      // Get metrics
      const metrics = await client.getVMMetrics(newVM.name);
      if (metrics) {
        console.log(`\nMetrics for ${newVM.name}:`);
        console.log(`  CPU: ${metrics.cpu_usage}%`);
        console.log(`  Memory: ${metrics.memory_usage} bytes`);
      }

      // Connect to console
      const console = client.connectConsole(newVM.name, 'vnc');

      // Close after 5 seconds
      setTimeout(() => {
        console.close();
      }, 5000);
    }
  }
})();
```

---

## Go Client

```go
package main

import (
    "bytes"
    "encoding/json"
    "fmt"
    "io"
    "net/http"
)

type KubeVMClient struct {
    BaseURL      string
    AccessToken  string
    RefreshToken string
    HTTPClient   *http.Client
}

func NewClient(baseURL string) *KubeVMClient {
    return &KubeVMClient{
        BaseURL:    baseURL,
        HTTPClient: &http.Client{},
    }
}

func (c *KubeVMClient) Login(username, password string) error {
    url := fmt.Sprintf("%s/api/v1/auth/login", c.BaseURL)
    data := map[string]string{
        "username": username,
        "password": password,
    }

    jsonData, _ := json.Marshal(data)
    resp, err := c.HTTPClient.Post(url, "application/json", bytes.NewBuffer(jsonData))
    if err != nil {
        return err
    }
    defer resp.Body.Close()

    if resp.StatusCode != 200 {
        return fmt.Errorf("login failed: %d", resp.StatusCode)
    }

    var result map[string]interface{}
    json.NewDecoder(resp.Body).Decode(&result)

    c.AccessToken = result["token"].(string)
    if refresh, ok := result["refresh_token"].(string); ok {
        c.RefreshToken = refresh
    }

    fmt.Printf("✓ Logged in as %s\n", result["user"])
    return nil
}

func (c *KubeVMClient) request(method, path string, body interface{}) (*http.Response, error) {
    url := fmt.Sprintf("%s%s", c.BaseURL, path)

    var bodyReader io.Reader
    if body != nil {
        jsonData, _ := json.Marshal(body)
        bodyReader = bytes.NewBuffer(jsonData)
    }

    req, err := http.NewRequest(method, url, bodyReader)
    if err != nil {
        return nil, err
    }

    req.Header.Set("Content-Type", "application/json")
    if c.AccessToken != "" {
        req.Header.Set("Authorization", "Bearer "+c.AccessToken)
    }

    return c.HTTPClient.Do(req)
}

func (c *KubeVMClient) ListVMs() ([]map[string]interface{}, error) {
    resp, err := c.request("GET", "/api/v1/vms", nil)
    if err != nil {
        return nil, err
    }
    defer resp.Body.Close()

    var result map[string]interface{}
    json.NewDecoder(resp.Body).Decode(&result)

    if vms, ok := result["vms"].([]interface{}); ok {
        vmList := make([]map[string]interface{}, len(vms))
        for i, vm := range vms {
            vmList[i] = vm.(map[string]interface{})
        }
        return vmList, nil
    }

    return []map[string]interface{}{}, nil
}

func main() {
    client := NewClient("http://localhost:8080")

    if err := client.Login("admin", "admin"); err != nil {
        fmt.Printf("✗ Login error: %v\n", err)
        return
    }

    vms, err := client.ListVMs()
    if err != nil {
        fmt.Printf("✗ List VMs error: %v\n", err)
        return
    }

    fmt.Printf("\nFound %d VMs:\n", len(vms))
    for _, vm := range vms {
        fmt.Printf("  - %s: %s\n", vm["name"], vm["status"])
    }
}
```

---

## cURL Examples

### Authentication
```bash
# Login
curl -X POST http://localhost:8080/api/v1/auth/login \
  -H "Content-Type: application/json" \
  -d '{"username":"admin","password":"admin"}'

# Save token
TOKEN="<your-token-here>"
```

### VM Operations
```bash
# List VMs
curl http://localhost:8080/api/v1/vms \
  -H "Authorization: Bearer $TOKEN"

# Create VM
curl -X POST http://localhost:8080/api/v1/vms \
  -H "Authorization: Bearer $TOKEN" \
  -H "Content-Type: application/json" \
  -d '{
    "name": "test-vm",
    "cpu": 2,
    "memory": "4Gi",
    "disk": "20Gi",
    "image": "quay.io/containerdisks/ubuntu:22.04"
  }'

# Get VM details
curl http://localhost:8080/api/v1/vms/test-vm \
  -H "Authorization: Bearer $TOKEN"

# Start VM
curl -X POST http://localhost:8080/api/v1/vms/test-vm/start \
  -H "Authorization: Bearer $TOKEN"

# Get VM metrics
curl http://localhost:8080/api/v1/vms/test-vm/metrics \
  -H "Authorization: Bearer $TOKEN"
```

### AI Features
```bash
# Trigger auto-heal
curl -X POST http://localhost:8080/api/v1/ai/heal/test-vm \
  -H "Authorization: Bearer $TOKEN"

# Get recommendations
curl http://localhost:8080/api/v1/ai/recommendations/test-vm \
  -H "Authorization: Bearer $TOKEN"

# Get cost analysis
curl http://localhost:8080/api/v1/ai/cost/analyze/test-vm \
  -H "Authorization: Bearer $TOKEN"
```

---

## WebSocket Console

### JavaScript/Browser
```javascript
const vmId = 'test-vm';
const consoleType = 'vnc'; // or 'serial'
const ws = new WebSocket(`ws://localhost:8080/api/v1/vms/${vmId}/console?type=${consoleType}`);

ws.onopen = () => {
  console.log('Console connected');
};

ws.onmessage = (event) => {
  const data = JSON.parse(event.data);
  console.log('Console data:', data);
};

ws.onerror = (error) => {
  console.error('Console error:', error);
};

ws.onclose = () => {
  console.log('Console disconnected');
};
```

### Python
```python
from websocket import create_connection

vm_id = "test-vm"
ws_url = f"ws://localhost:8080/api/v1/vms/{vm_id}/console?type=vnc"

ws = create_connection(ws_url)
print("Console connected")

while True:
    message = ws.recv()
    print(f"Received: {message}")

ws.close()
```

---

## Error Handling

All API endpoints return consistent error responses:

```json
{
  "error": "Error message",
  "details": "Additional details (optional)"
}
```

Common HTTP status codes:
- `200` - Success
- `400` - Bad request (invalid input)
- `401` - Unauthorized (missing/invalid token)
- `403` - Forbidden (insufficient permissions)
- `404` - Not found
- `500` - Internal server error

---

## Best Practices

1. **Token Management**: Store tokens securely, refresh before expiry
2. **Error Handling**: Always check response status codes
3. **Rate Limiting**: Implement backoff for failed requests
4. **Connection Pooling**: Reuse HTTP connections when possible
5. **Timeouts**: Set appropriate timeouts for long-running operations

---

For complete API reference, see [IMPLEMENTATION_COMPLETE.md](./IMPLEMENTATION_COMPLETE.md)
