# Install

## Requirements

- Go 1.24 or later (the `go` line of go.mod).
- No C compiler.

## Install

```sh
go get ricemath.com/steam@latest
```

For a fixed version, use `go get ricemath.com/steam@v0.1.1`.

Import the package:

```go
import "ricemath.com/steam"
```

## Check

```go
package main

import (
	"fmt"

	"ricemath.com/steam"
)

func main() {
	p, _ := steam.SaturationPressure(373.15)
	fmt.Println(p)
}
```

## GOPROXY=direct

With GOPROXY=direct, use Go 1.25 or later. The ricemath.com go-import page names the go/ folder of the repository. Go reads this from 1.25.

## Offline builds

Run `go mod vendor` once, then build with `-mod=vendor`.

## Work from a clone

```sh
git clone https://github.com/ricemath/ricemath-steam
cd ricemath-steam/go
go test ./...
```

The tests that need the repository run only there.

## Maintainers

The folder cgo holds the package `ricemath.com/steam/cgo`. It uses the C library of this repository. Its tag is `ricemath_capi`.
