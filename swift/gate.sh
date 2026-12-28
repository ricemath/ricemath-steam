#!/usr/bin/env bash
# Gate step of the Swift package: generator check, build with warnings as errors, XCTest, and
# the example of the page. A missing swift is the only reason for SKIPPED.
set -euo pipefail
here=${BASH_SOURCE[0]}
case $here in */*) here=${here%/*} ;; *) here=. ;; esac
cd "$here/.."

command -v swift >/dev/null 2>&1 || { echo "SKIPPED: Swift: swift is not installed, nothing was tested"; exit 0; }

fail() { echo "swift/gate.sh: ERROR: $*" >&2; exit 1; }

cargo build --release --offline --locked -p ricemath-steam-capi
test -f target/release/libricemath_steam_capi.so || fail "target/release/libricemath_steam_capi.so is missing"

python3 -I tools/gen_swift.py --check || fail "the generated files differ from the generator output"
if grep -q "unsafeFlags" swift/Package.swift; then fail "Package.swift must have no unsafeFlags"; fi
for file in swift/Sources/RiceMathSteam/Types.swift swift/Sources/RiceMathSteam/Plain.swift \
  swift/Sources/RiceMathSteam/Measured.swift swift/Sources/RiceMathSteam/Propagate.swift; do
  head -n 3 "$file" | grep -q "DO NOT EDIT" || fail "$file has no DO NOT EDIT in its first 3 lines"
done

# The replay data is in tests/fixtures and tests/data: the tests read it from the repository.
mkdir -p target/swift
lib="$PWD/target/release"
log=target/swift/test.log
swift test --package-path swift --scratch-path "$PWD/target/swift" \
  -Xswiftc -warnings-as-errors -Xlinker -L -Xlinker "$lib" -Xlinker -rpath -Xlinker "$lib" 2>&1 | tee "$log"
summary=$(grep -E "Executed [0-9]+ tests?, with" "$log" | tail -n 1 || true)
[ -n "$summary" ] || fail "no XCTest summary line: no test was executed"
count=$(echo "$summary" | sed -E 's/.*Executed ([0-9]+) tests?.*/\1/')
[ "$count" -gt 0 ] || fail "XCTest executed 0 tests"
echo "$summary" | grep -q "skipped" && fail "a test was skipped: $summary"
echo "$summary" | grep -qE "with 0 failures" || fail "a test failed: $summary"
grep -q "warning:" "$log" && fail "the build or the tests gave a warning"

# The example of the page: build it, run it, and compare with the output of the page.
python3 -I - <<'GATEPY'
import re
import sys
from pathlib import Path

page = Path("swift/README.md").read_text(encoding="utf-8")
quick = page.partition("\n## Quick start\n")[2].partition("\n## ")[0]
code = re.search(r"```swift\n(.*?)```\n\s*```text\n(.*?)```", quick, re.DOTALL)
if code is None:
    sys.exit("swift/gate.sh: ERROR: the page has no swift block followed by a text block")
if code.group(1) != Path("swift/Sources/RiceMathSteamExample/main.swift").read_text(encoding="utf-8"):
    sys.exit("swift/gate.sh: ERROR: the example of the page differs from RiceMathSteamExample/main.swift")
Path("target/swift/example.expected").write_text(code.group(2), encoding="utf-8")
GATEPY
swift build --package-path swift --scratch-path "$PWD/target/swift" --product RiceMathSteamExample \
  -Xswiftc -warnings-as-errors -Xlinker -L -Xlinker "$lib" -Xlinker -rpath -Xlinker "$lib"
LD_LIBRARY_PATH="$lib" target/swift/debug/RiceMathSteamExample > target/swift/example.out
diff -u target/swift/example.expected target/swift/example.out || fail "the output of the example differs from the page"
echo "swift/gate.sh: ok, $count tests"
