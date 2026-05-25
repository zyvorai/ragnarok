# Ragnarok Python client (minimal)

Track **5** — stdlib-only helper. Requires Python 3.10+.

```python
from ragnarok_client import RagnarokClient

client = RagnarokClient("http://localhost:5010", token="...")
print(client.health())
print(client.list_vms(limit=10))
```

Publish to PyPI as `ragnarok-sdk` in S2.
