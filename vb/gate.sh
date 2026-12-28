#!/usr/bin/env bash
# Gate of the Visual Basic package: build, tests, and the examples of the page.
set -euo pipefail
cd "$(dirname "$0")/.."

command -v dotnet >/dev/null 2>&1 || { echo "SKIPPED: Visual Basic: dotnet is not installed, nothing was tested"; exit 0; }

cargo build --release --offline --locked -p ricemath-steam-capi
lib="$PWD/target/release/libricemath_steam_capi.so"
test -f "$lib"

out=target/vb
nosrc="$out/nosrc"
mkdir -p "$out"
rm -rf "$nosrc"
mkdir -p "$nosrc"

# The examples of the page: each vb block with the text block after it.
rm -rf "$out/page"
mkdir -p "$out/page"
awk -v dir="$out/page" '
  /^```vb$/ { n++; code = sprintf("%s/ex%d.vb", dir, n); m = 1; next }
  m == 1 && /^```$/ { m = 2; next }
  m == 1 { print > code; next }
  m == 2 && /^```text$/ { expf = sprintf("%s/ex%d.txt", dir, n); m = 3; next }
  m == 3 && /^```$/ { m = 0; next }
  m == 3 { print > expf }
' vb/README.md
count=$(find "$out/page" -name 'ex*.vb' | wc -l)
[ "$count" -ge 2 ] || { echo "gate: ERROR: the page has fewer than 2 vb examples"; exit 1; }
for vbfile in "$out"/page/ex*.vb; do
  n="${vbfile##*/ex}"; n="${n%.vb}"
  d="$out/page/p$n"
  mkdir -p "$d"
  cp "$vbfile" "$d/Program.vb"
  sed 's#\.\./\.\./csharp#../../../../csharp#' vb/example/Example.vbproj > "$d/Example.vbproj"
done

build() {
  dotnet build "$1" -c Release -warnaserror -nologo -v q -p:RestoreSources="$PWD/$nosrc" -p:OptionStrict=On -p:OptionExplicit=On
}
build vb/tests/RiceMath.Steam.Vb.Tests.vbproj
build vb/example/Example.vbproj
for d in "$out"/page/p*/; do
  # Each page example is built from a copy: the reference path is relative to the copy.
  build "${d}Example.vbproj"
done

export RICEMATH_STEAM_LIB="$lib"
dotnet run --no-build -c Release --project vb/tests/RiceMath.Steam.Vb.Tests.vbproj
dotnet run --no-build -c Release --project vb/example/Example.vbproj | diff -u "$out/page/ex1.txt" - || {
  echo "gate: ERROR: the example project differs from the first example of the page"; exit 1; }
for d in "$out"/page/p*/; do
  n="${d%/}"; n="${n##*/p}"
  dotnet run --no-build -c Release --project "${d}Example.vbproj" | diff -u "$out/page/ex$n.txt" -
done
echo "Visual Basic: gate passed"
