#!/usr/bin/env bash
# Gate of the Kotlin package: generator check, build, tests and the example of the page.
set -euo pipefail
cd "$(dirname "$0")/.."

command -v kotlinc >/dev/null 2>&1 || { echo "SKIPPED: Kotlin: kotlinc is not installed, nothing was tested"; exit 0; }
for tool in javac java; do
  command -v "$tool" >/dev/null 2>&1 || { echo "gate: ERROR: $tool is not installed"; exit 1; }
done
kotlin_home="$(dirname "$(dirname "$(readlink -f "$(command -v kotlinc)")")")"
stdlib="$kotlin_home/lib/kotlin-stdlib.jar"
[ -f "$stdlib" ] || { echo "gate: ERROR: $stdlib not found"; exit 1; }

python3 -I tools/gen_kotlin.py --check

cargo build --release --offline --locked -p ricemath-steam-capi
lib="$PWD/target/release/libricemath_steam_capi.so"
test -f "$lib"

out=target/kotlin
rm -rf "$out"
mkdir -p "$out/java" "$out/main" "$out/test" "$out/example"
javac --release 22 -d "$out/java" java/src/main/java/com/ricemath/steam/*.java
kotlinc -Werror -jvm-target 22 -cp "$out/java" -d "$out/main" \
  kotlin/src/main/kotlin/com/ricemath/steam/kotlin/*.kt
kotlinc -Werror -jvm-target 22 -cp "$out/java:$out/main" -d "$out/test" kotlin/src/test/kotlin/*.kt

run() {
  java --enable-native-access=ALL-UNNAMED -Dricemath.steam.lib="$lib" "$@"
}
for t in coverage page errors replay; do
  run -cp "$out/java:$out/main:$out/test:$stdlib" TestMainKt "$t" 2>/dev/null
done

# The example of the page: the first kotlin block and the text block after it.
awk '/^```kotlin$/ && !done {m=1; next} m==1 && /^```$/ {m=2; done=1; next} m==1 {print}' \
  kotlin/README.md > "$out/example/ReadmeExample.kt"
awk '/^```kotlin$/ && !seen {seen=1} seen && /^```text$/ {m=1; next} m==1 && /^```$/ {exit} m==1 {print}' \
  kotlin/README.md > "$out/example/expected.txt"
test -s "$out/example/ReadmeExample.kt"
test -s "$out/example/expected.txt"
kotlinc -Werror -jvm-target 22 -cp "$out/java:$out/main" -d "$out/example" "$out/example/ReadmeExample.kt"
run -cp "$out/java:$out/main:$out/example:$stdlib" ReadmeExampleKt 2>/dev/null \
  | diff -u "$out/example/expected.txt" -
echo "Kotlin: gate passed"
