#!/usr/bin/env bash
# The gate: every check of the repository. Run from anywhere: nice -n 10 tools/gate.sh
# Offline on purpose: nothing here may reach the network. The last line of a green run is
# "GATE GREEN".
set -euo pipefail
export PATH="$HOME/.local/bin:$HOME/.cargo/bin:$PATH"
cd "$(dirname "$0")/.."
export CARGO_NET_OFFLINE=true
J="-j 2"

step() { printf '\n== %s\n' "$*"; }

step "fixtures match tests/fixtures/MANIFEST (standard-library check)"
python3 -I tools/check_fixtures.py

step "each public function is in a spec, each spec names a function module (standard-library check)"
python3 -I tools/check_specs.py

step "each public function has its rustdoc sections (standard-library check)"
python3 -I tools/lint/check_fn_docs.py

step "cargo fmt --check"
cargo fmt --all --check

step "cargo clippy -D warnings"
cargo clippy --offline --locked $J --workspace --all-targets -- -D warnings

have() { command -v "$1" >/dev/null 2>&1 || { echo "SKIPPED: $1 is not installed"; return 1; }; }
step "lint standard v1"
python3 -I tools/lint/check_lints.py
python3 -I tools/lint/check_lints.py --self-test
step "C lint v1"
C_INC="-I capi/include"; C_HEADERS="capi/include/*.h"; C_FILES=$(find capi -name '*.c' 2>/dev/null | sort || true)
if [ -z "$C_FILES" ]; then echo "SKIPPED: no C files"
elif have gcc; then
  W="-Wall -Wextra -Wpedantic -Werror"
  cargo build --offline --locked $J --release --manifest-path capi/Cargo.toml
  for f in $C_FILES; do gcc -std=c99 $W -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer $C_INC -c "$f" -o /dev/null; done
  for h in $C_HEADERS; do echo "#include \"$h\"" | gcc -std=c11 $W -fsyntax-only -I . -x c -; echo "#include \"$h\"" | g++ -std=c++11 $W -fsyntax-only -I . -x c++ -; done
  if [ -f capi/tests/smoke.c ]; then gcc -std=c99 -g -fsanitize=address,undefined -fno-sanitize-recover=all $C_INC capi/tests/smoke.c target/release/lib*_capi.a -ldl -lpthread -lm -o target/release/lint-asan; target/release/lint-asan > /dev/null; fi
  if have clang-tidy; then clang-tidy --config-file=tools/lint/clang-tidy.yaml --quiet $C_FILES -- -std=c99 $C_INC; fi
  if have cppcheck; then cppcheck --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c99 --quiet $C_INC $C_FILES; fi
fi
step "JavaScript lint v1"
JS_FILES=$(find wasm js tools \( -name '*.js' -o -name '*.mjs' \) 2>/dev/null | sort || true)
if [ -z "$JS_FILES" ]; then echo "SKIPPED: no JavaScript files"; fi
for f in $JS_FILES; do if have node; then node --check "$f"; fi; done
if [ -n "$(find wasm/js -name '*.js' 2>/dev/null || true)" ] && have tsc; then tsc -p tools/lint/tsconfig.lint.json; fi
step "Python lint v1"
if have ruff; then ruff check --config tools/lint/ruff-baseline.toml $(find tools tests -name '*.py' | sort); fi
step "shell lint v1"
for f in $(find tools -name '*.sh' | sort); do bash -n "$f"; done

step "cargo test"
cargo test --offline --locked $J --workspace

step "validation report matches committed output"
cargo run --offline --locked $J --example validation_report -- target/validation-report.json
cmp target/validation-report.json docs/validation-report.json

step "cargo test --no-default-features (no_std mode on the host)"
cargo test --offline --locked $J --no-default-features

step "cargo doc, warnings are errors"
RUSTDOCFLAGS="-D warnings" cargo doc --offline --locked $J --workspace --no-deps

step "no_std build for a microcontroller target (thumbv7em-none-eabihf)"
if rustup target list --installed 2>/dev/null | grep -qx thumbv7em-none-eabihf; then
  cargo build --offline --locked $J --no-default-features --target thumbv7em-none-eabihf
else
  echo "SKIPPED: rust target thumbv7em-none-eabihf is not installed on this host"
fi

step "C library: header is generated"
python3 -I tools/gen_capi.py --check

step "C library: release build"
cargo build --offline --locked $J --release -p ricemath-steam-capi
mkdir -p target/capi

step "C library: C99 smoke test"
if command -v cc >/dev/null 2>&1; then
  cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/tests/smoke.c target/release/libricemath_steam_capi.a -ldl -lpthread -lm -o target/capi/smoke
  target/capi/smoke
else
  echo "SKIPPED: cc is not installed; C library smoke test"
fi

step "C library: no_std static library for thumbv7em-none-eabihf"
if rustup target list --installed 2>/dev/null | grep -qx thumbv7em-none-eabihf; then
  cargo rustc --offline --locked $J --release -p ricemath-steam-capi --lib --crate-type staticlib --no-default-features --target thumbv7em-none-eabihf -- -D warnings
  test -s target/thumbv7em-none-eabihf/release/libricemath_steam_capi.a
else
  echo "SKIPPED: rust target thumbv7em-none-eabihf is not installed on this host; no_std C library"
fi

step "C library: example of docs/c-api.md, static and shared library, output as in the document"
if command -v cc >/dev/null 2>&1; then
  cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/examples/example.c target/release/libricemath_steam_capi.a -ldl -lpthread -lm -o target/capi/example
  cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/examples/example.c -L target/release -lricemath_steam_capi -lm -o target/capi/example-shared
  awk '/^<!-- expected output of capi\/examples\/example.c -->$/ {m=1; next} m==1 && /^```text$/ {m=2; next} m==2 && /^```$/ {exit} m==2 {print}' docs/c-api.md > target/capi/example.expected
  test -s target/capi/example.expected
  target/capi/example | diff -u target/capi/example.expected -
  LD_LIBRARY_PATH=target/release target/capi/example-shared | diff -u target/capi/example.expected -
else
  echo "SKIPPED: cc is not installed; C library example"
fi

export PATH="$PATH:$HOME/.local/go/bin:$HOME/.local/bin:$HOME/go/bin"
export GOTOOLCHAIN=local GOPROXY=off GOWORK=off GOFLAGS=
have_go() {
  command -v go >/dev/null 2>&1 || { echo "SKIPPED: go is not installed; $1"; return 1; }
}

step "Go: build, vet, standard library only (go/)"
if have_go "build and vet"; then
  test ! -e go/go.sum
  ! grep -q '^require' go/go.mod
  (cd go && go build ./... && go vet ./...)
fi

step "Go: gofumpt -l and goimports -l print nothing"
if have_go "formatters"; then
  for tool in gofumpt goimports; do
    if have "$tool"; then
      out=$("$tool" -l go)
      if [ -n "$out" ]; then printf '%s\n' "$out"; exit 1; fi
    fi
  done
fi

step "Go: staticcheck and golangci-lint"
if have_go "static analysis"; then
  if have staticcheck; then (cd go && staticcheck ./...); fi
  if have golangci-lint; then (cd go && golangci-lint run ./...); fi
fi

step "Go: tests with the race detector, benchmarks once"
if have_go "tests and benchmarks"; then
  if command -v cc >/dev/null 2>&1; then
    (cd go && CGO_ENABLED=1 go test -race -count=1 ./... && CGO_ENABLED=1 go test -run '^$' -bench . -benchtime 1x ./...)
  else
    echo "SKIPPED: cc is not installed; Go race detector and cgo package"
    (cd go && CGO_ENABLED=0 go test -count=1 ./... && CGO_ENABLED=0 go test -run '^$' -bench . -benchtime 1x ./...)
  fi
fi

step "Go: cross builds linux/arm64 darwin/arm64 windows/amd64 js/wasm, big-endian linux/s390x"
if have_go "cross builds"; then
  for pair in linux/arm64 darwin/arm64 windows/amd64 js/wasm linux/s390x; do
    (cd go && CGO_ENABLED=0 GOOS=${pair%/*} GOARCH=${pair#*/} go build ./...)
  done
  (cd go && CGO_ENABLED=0 GOOS=linux GOARCH=s390x go vet ./...)
fi

step "WebAssembly: module builds; types check and fixture replay under Node, same bits as the native build"
if ! have node; then :
elif [ ! -d "$(rustc --print sysroot)/lib/rustlib/wasm32-unknown-unknown" ]; then
  echo "SKIPPED: the target wasm32-unknown-unknown is not installed; WebAssembly module"
else
  mkdir -p target/wasm
  cargo build --offline --locked $J --release --target wasm32-unknown-unknown -p ricemath-steam-wasm
  cp target/wasm32-unknown-unknown/release/ricemath_steam_wasm.wasm target/wasm/steam.wasm
  node wasm/tests/check-types.mjs target/wasm/steam.wasm
  cargo run --offline --locked $J --quiet -p ricemath-steam-wasm --example fixture_results > target/wasm/fixture_results.tsv
  node wasm/tests/replay.mjs target/wasm/steam.wasm target/wasm/fixture_results.tsv
fi

step "WebAssembly: example of docs/wasm.md, output as in the document"
if ! have node; then :
elif [ ! -d "$(rustc --print sysroot)/lib/rustlib/wasm32-unknown-unknown" ]; then
  echo "SKIPPED: the target wasm32-unknown-unknown is not installed; WebAssembly example"
else
  node wasm/js/example.mjs target/wasm/steam.wasm > target/wasm/example.out
  awk '/^<!-- expected output of wasm\/js\/example.mjs -->$/ {m=1; next} m==1 && /^```text$/ {m=2; next} m==2 && /^```$/ {exit} m==2 {print}' docs/wasm.md > target/wasm/example.expected
  test -s target/wasm/example.expected
  diff -u target/wasm/example.expected target/wasm/example.out
fi

step "Python: package lint and formatting"
if have ruff; then
  ruff check --config tools/lint/ruff.toml python
  ruff format --config tools/lint/ruff.toml --check python
fi
step "Python: ctypes package tests against the release C library"
if python3 -c 'import pytest' >/dev/null 2>&1; then
  mkdir -p target/python
  cargo run --offline --locked $J --quiet -p ricemath-steam-wasm --example fixture_results > target/python/fixture_results.tsv
  RICEMATH_STEAM_RESULTS="$PWD/target/python/fixture_results.tsv" PYTHONPATH=python python3 -m pytest -q python/tests
else
  echo "SKIPPED: pytest is not installed; Python package tests"
fi

PATH="$PATH:$HOME/perl5/bin"; export PERL5LIB="$HOME/perl5/lib/perl5${PERL5LIB:+:$PERL5LIB}"

step "Perl: perl -c and podchecker (perl/)"
if have perl; then
  for f in $(find perl -type f \( -name '*.pm' -o -name '*.t' -o -name '*.pl' -o -name 'Makefile.PL' \) | sort); do
    perl -Iperl/lib -c "$f"
  done
  if have podchecker; then
    for f in $(find perl -type f -name '*.pm' | sort); do
      rc=0
      out=$(podchecker -warnings -warnings "$f" 2>&1) || rc=$?
      if [ "$rc" -ne 0 ] || printf '%s\n' "$out" | grep -q '^\*\*\* \(ERROR\|WARNING\)'; then
        printf '%s\n' "$out"
        exit 1
      fi
    done
  fi
fi

step "Perl: perlcritic severity 3 with perl/.perlcriticrc"
perl_bad=$(grep -rnE '##[[:space:]]*no[[:space:]]+critic' perl | grep -vE '## no critic \([A-Za-z]+::[A-Za-z:]+\) -- ' || true)
if [ -n "$perl_bad" ]; then
  printf '%s\n' "$perl_bad"
  echo "a no critic line needs a named policy and ' -- reason'"
  exit 1
fi
if have perlcritic; then
  find perl -type f \( -name '*.pm' -o -name '*.t' -o -name '*.pl' -o -name 'Makefile.PL' \) | sort | xargs perlcritic --profile perl/.perlcriticrc
fi

step "Perl: perltidy -st shows no change"
if have perltidy; then
  for f in $(find perl -type f \( -name '*.pm' -o -name '*.t' -o -name '*.pl' -o -name 'Makefile.PL' \) | sort); do
    perltidy --profile=perl/.perltidyrc -st "$f" | diff -u "$f" -
  done
fi

step "Perl: tests under prove"
if ! perl -MFFI::Platypus=2.00 -e1 2>/dev/null; then
  echo "SKIPPED: Perl module FFI::Platypus 2.00 is not installed; Perl tests"
elif ! perl -MTest2::V0 -e1 2>/dev/null; then
  echo "SKIPPED: Perl module Test2::V0 is not installed; Perl tests"
else
  cargo build --offline --locked $J --release -p ricemath-steam-capi
  mkdir -p target/perl
  cargo run --offline --locked $J --quiet -p ricemath-steam-wasm --example fixture_results > target/perl/fixture_results.tsv
  RICEMATH_STEAM_LIB="$PWD/target/release/libricemath_steam_capi.so" RICEMATH_STEAM_RESULTS="$PWD/target/perl/fixture_results.tsv" prove -I perl/lib -r perl/t
fi

MATLAB_T0=$SECONDS
step "MATLAB: generated files match the C header"
python3 -I tools/matlab/gen_mex.py --check

step "MATLAB: miss_hit mh_style, mh_lint, mh_metric --ci (matlab/)"
BAD_STYLE=$(grep -rn 'mh:ignore_style' matlab --include='*.m' | grep -v -e 'mh:ignore_style -- [^ ]' || true)
BAD_JUSTIFY=$(grep -rn 'pragma Justify' matlab --include='*.m' | grep -v -E 'Justify\([a-z_]+, *"[^"]*", *"[^"]+"\)' || true)
if [ -n "$BAD_STYLE$BAD_JUSTIFY" ]; then echo "lint exception without a reason: $BAD_STYLE $BAD_JUSTIFY"; exit 1; fi
for mh in mh_style mh_lint; do
  if have "$mh"; then "$mh" matlab; else echo "SKIPPED: $mh is not installed"; fi
done
if have mh_metric; then mh_metric --ci matlab; else echo "SKIPPED: mh_metric is not installed"; fi

step "MATLAB: MEX gateway C lint"
if ! have mkoctfile; then echo "SKIPPED: mkoctfile is not installed; MEX gateway C lint"
else
  MX_INC="-Icapi/include -Imatlab/src -Imatlab/generated -isystem $(mkoctfile -p OCTINCLUDEDIR)"
  gcc -std=c99 -Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer $MX_INC -c matlab/src/mex_core.c -o /dev/null
  if have clang-tidy; then clang-tidy --config-file=tools/lint/clang-tidy.yaml --quiet matlab/src/mex_core.c -- -std=c99 $MX_INC; else echo "SKIPPED: clang-tidy is not installed"; fi
  if have cppcheck; then cppcheck --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c99 --quiet -Icapi/include -Imatlab/src -Imatlab/generated -I"$(mkoctfile -p OCTINCLUDEDIR)" matlab/src/mex_core.c; else echo "SKIPPED: cppcheck is not installed"; fi
fi

step "MATLAB: mkoctfile --mex build and Octave tests"
if ! have octave || ! have mkoctfile; then echo "SKIPPED: octave or mkoctfile is not installed; MEX build and Octave tests"
else
  cargo build --offline --locked $J --release -p ricemath-steam-capi
  mkdir -p target/matlab
  CFLAGS="-std=c99 -Wall -Wextra -Werror" mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_steam_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_steam_mex.mex
  cargo run --offline --locked $J --quiet -p ricemath-steam-wasm --example fixture_results > target/matlab/fixture_results.tsv
  RICEMATH_STEAM_RESULTS="$PWD/target/matlab/fixture_results.tsv" octave --no-gui --no-window-system --norc --quiet --eval "addpath('matlab/src', 'matlab/generated', 'target/matlab', 'matlab/tests'); exit(run_tests())"
fi
echo "MATLAB steps: $((SECONDS - MATLAB_T0)) s"

EXCEL_T0=$SECONDS
JS_TOOLS="${RICEMATH_JS_TOOLS:-$HOME/.local/share/ricemath-js-tools}"
PATH="$JS_TOOLS/node_modules/.bin:$PATH"

step "Excel: functions.json matches the JSDoc"
if [ ! -f excel/tools/addin.mjs ]; then echo "SKIPPED: excel/tools/addin.mjs is not present"
elif have node; then node excel/tools/addin.mjs functions-json --check; fi

step "Excel: tsc --strict --noEmit"
if have tsc; then
  tsc -p excel/tsconfig.json --noEmit
  if [ -d "$JS_TOOLS/node_modules/@types/node" ]; then
    tsc --strict --noEmit --target ES2022 --module NodeNext --erasableSyntaxOnly --rewriteRelativeImportExtensions --verbatimModuleSyntax --noUncheckedIndexedAccess --types node --typeRoots "$JS_TOOLS/node_modules/@types" excel/tests/*.test.ts
  else echo "SKIPPED: @types/node is not installed; Excel test types"; fi
fi

step "Excel: eslint (typescript-eslint strict) and prettier --check"
EXCEL_BAD=$(grep -rn 'eslint-disable' excel --include='*.ts' --include='*.js' --include='*.mjs' | grep -vE '// eslint-disable-next-line [@A-Za-z0-9_/-]+ -- [^[:space:]]' || true)
if [ -n "$EXCEL_BAD" ]; then
  printf '%s\n' "$EXCEL_BAD"
  echo "eslint-disable needs a named rule and ' -- reason'"
  exit 1
fi
if ! have eslint; then :
elif [ ! -d "$JS_TOOLS/node_modules/typescript-eslint" ]; then
  echo "SKIPPED: typescript-eslint is not installed"
else eslint --config excel/eslint.config.mjs --max-warnings 0 excel/src excel/tests; fi
if have prettier; then prettier --config excel/package.json --check excel; fi

step "Excel: manifest check"
if [ ! -f excel/manifest.xml ]; then echo "SKIPPED: excel/manifest.xml is not present"
elif have node; then node excel/tools/addin.mjs check-manifest; fi

step "Excel: custom functions under Node over the wasm module"
if ! have node; then :
elif [ ! -d "$(rustc --print sysroot)/lib/rustlib/wasm32-unknown-unknown" ]; then
  echo "SKIPPED: the target wasm32-unknown-unknown is not installed; Excel functions"
else
  RICEMATH_STEAM_WASM="$PWD/target/wasm/steam.wasm" RICEMATH_STEAM_RESULTS="$PWD/target/wasm/fixture_results.tsv" node --experimental-strip-types --test excel/tests/*.test.ts
fi

step "Excel: add-in build"
if [ ! -f excel/tools/addin.mjs ]; then echo "SKIPPED: excel/tools/addin.mjs is not present"
elif have node && have tsc; then node excel/tools/addin.mjs build target/excel/dist; fi
echo "Excel steps: $((SECONDS - EXCEL_T0)) s"


XLL_T0=$SECONDS
XLL_CC=x86_64-w64-mingw32-gcc
XLL_TARGET=x86_64-pc-windows-gnu
xll_ready() {
  if ! command -v "$XLL_CC" >/dev/null 2>&1; then
    echo "SKIPPED: $XLL_CC is not installed; XLL"; return 1
  fi
  if ! rustup target list --installed | grep -qx "$XLL_TARGET"; then
    echo "SKIPPED: Rust target $XLL_TARGET is not installed; XLL"; return 1
  fi
}
XLL_FLAGS="-std=c11 -O2 -Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer -Icapi/include -Iexcel-xll/src"
step "XLL: capi static library (windows-gnu)"
if xll_ready; then
  nice -n 10 cargo build --offline --locked $J --release --target "$XLL_TARGET" -p ricemath-steam-capi
fi
step "XLL: cross build with -Werror"
if xll_ready; then
  mkdir -p target/xll
  XLL_NATIVE_OUTPUT=$(nice -n 10 cargo rustc --offline --locked $J --release --target "$XLL_TARGET" -p ricemath-steam-capi --lib --crate-type staticlib -- --print native-static-libs 2>&1)
  NATIVE=$(printf '%s\n' "$XLL_NATIVE_OUTPUT" | sed -n 's/.*native-static-libs: //p' | tail -n 1)
  NATIVE=${NATIVE:--lkernel32 -ladvapi32 -lntdll -luserenv -lws2_32 -lbcrypt}
  XLL_LIB="target/$XLL_TARGET/release/libricemath_steam_capi.a"
  "$XLL_CC" $XLL_FLAGS -shared excel-xll/src/xll.c "$XLL_LIB" $NATIVE -o target/xll/ricemath_steam.xll
  "$XLL_CC" $XLL_FLAGS excel-xll/tests/harness.c "$XLL_LIB" $NATIVE -o target/xll/harness.exe
fi
step "XLL: clang-tidy and cppcheck"
if xll_ready; then
  XLL_INCLUDE=$("$XLL_CC" -print-file-name=include)
  XLL_SYSTEM=$("$XLL_CC" -print-sysroot)
  XLL_SYSTEM="${XLL_SYSTEM:-/usr}/$("$XLL_CC" -dumpmachine)/include"
  if have clang-tidy; then
    clang-tidy --config-file=excel-xll/.clang-tidy --quiet excel-xll/src/xll.c excel-xll/tests/harness.c -- --target=x86_64-w64-mingw32 -std=c11 -Icapi/include -Iexcel-xll/src -isystem "$XLL_INCLUDE" -isystem "$XLL_SYSTEM"
  fi
  if have cppcheck; then
    cppcheck --platform=win64 --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c11 --quiet -Icapi/include -Iexcel-xll/src excel-xll/src/xll.c excel-xll/tests/harness.c
  fi
fi
step "XLL: UDF harness under wine"
if xll_ready && have wine; then
  nice -n 10 cargo run --offline --locked $J --quiet -p ricemath-steam-wasm --example fixture_results > target/xll/fixture_results.tsv
  WINEPREFIX="$PWD/target/xll/wine" WINEDEBUG=-all WINEDLLOVERRIDES="mscoree,mshtml=" wine target/xll/harness.exe target/xll/ricemath_steam.xll target/xll/fixture_results.tsv tests/fixtures
fi
echo "XLL steps: $((SECONDS - XLL_T0)) s"

printf '\nGATE GREEN\n'
