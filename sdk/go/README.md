# Ragnarok Go SDK

Go client for platform APIs (Phase 17).

```go
package main

import (
	"context"
	"fmt"
	"log"

	"github.com/zyvor/ragnarok/sdk/go/ragnarok"
)

func main() {
	c := ragnarok.NewClient("http://127.0.0.1:5010/api/v1", "YOUR_JWT")
	catalog, err := c.GetPhases(context.Background())
	if err != nil {
		log.Fatal(err)
	}
	fmt.Printf("Phases %d–%d: %d shipped\n", catalog.FromPhase, catalog.ToPhase, catalog.Shipped)

	advisor, _ := c.GetAutoscalingAdvisor(context.Background())
	fmt.Printf("RL advisor: %v\n", advisor["activeSignals"])
}
```

## Methods

- `GetPhases`, `GetEcosystemSummary`
- `ListVMs`, `Health`
- `GetAutoscalingAdvisor`, `GetFederatedLearningStatus`, `GetZeroTrustScore`
- `SyncMulticloudFromEnv`

See [docs/ROADMAP-PHASES-16-690.md](../../docs/ROADMAP-PHASES-16-690.md).
