# kasway (Go SDK)

Official Go SDK for the Kasway API (`resources/openapi.json`). Uses only the Go standard library.

## Quickstart

```go
package main

import (
    "context"
    "fmt"
    kasway "github.com/furatamasensei/kasway/sdk/go"
)

func main() {
    client := kasway.NewClient(
        kasway.WithBaseURL("https://api-sandbox.kasway.xyz/api"),
        kasway.WithBearerToken("kwt_..."),
    )
    networks, err := client.Public.GetNetworks(context.Background())
    fmt.Println(networks, err)
}
```

## Regenerate & Test

```bash
node ../../sdk/scripts/generate.mjs
go test -v ./...
```
