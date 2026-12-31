#!/bin/sh
# Lint of the languages other than Rust and Python: tools/lint.sh [--all | --list | LANGUAGE ...]
# With no argument it takes the languages whose folder has a change that no shared branch has. It builds nothing.
# A missing tool is an error. The gate runs it with --all.
set -u
cd "$(dirname "$0")/.." || exit 1
for place in "$HOME/.local/bin" "$HOME/.local/opt/gnatcheck/gate-bin" "$HOME/.local/rlang/bin" "$HOME/perl5/bin"; do
    PATH="$PATH:$place"
done
JS_TOOLS=${RICEMATH_JS_TOOLS:-$HOME/.local/share/ricemath-js-tools}
PATH="$JS_TOOLS/node_modules/.bin:$PATH"
export PATH LC_ALL=C.UTF-8
export PERL5LIB="$HOME/perl5/lib/perl5${PERL5LIB:+:$PERL5LIB}"
OUT=$(mktemp -d) || exit 1
trap 'rm -rf "$OUT"' 0
COBOL_FORM=-fixed
LANGUAGES="capi wasm go ada r java csharp fortran cobol perl matlab excel excel-xll kotlin php swift vb"

# Committed changes unique to this task, plus tracked and untracked working files.
changed() {
    git log --format= --name-only HEAD --not --exclude='origin/task/*' --remotes=origin
    git diff --name-only HEAD
    git ls-files --others --exclude-standard
}

files() { # files FOLDER PATTERN...: include tracked and new files below the folder
    folder=$1; shift
    for pattern in "$@"; do git ls-files --cached --others --exclude-standard -- "$folder/$pattern"; done |
        sort -u | while IFS= read -r file; do [ ! -f "$file" ] || printf '%s\n' "$file"; done
}

require_tool() { command -v "$1" >/dev/null 2>&1 || { echo "lint: required tool $1 is not installed" >&2; exit 1; }; }
fail() { echo "lint: $*" >&2; exit 1; }

lint_capi() {
    for tool in gcc g++ clang-tidy cppcheck; do require_tool "$tool"; done
    C_INC="-I capi/include"; C_HEADERS="capi/include/*.h"; C_FILES=$(files capi "*.c")
    W="-Wall -Wextra -Wpedantic -Werror"
      for f in $C_FILES; do gcc -std=c99 $W -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer $C_INC -c "$f" -o /dev/null; done
      for h in $C_HEADERS; do echo "#include \"$h\"" | gcc -std=c11 $W -fsyntax-only -I . -x c -; echo "#include \"$h\"" | g++ -std=c++11 $W -fsyntax-only -I . -x c++ -; done
      clang-tidy --config-file=tools/lint/clang-tidy.yaml --quiet $C_FILES -- -std=c99 $C_INC
      cppcheck --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c99 --quiet $C_INC $C_FILES
}

lint_wasm() {
    for tool in node; do require_tool "$tool"; done
    JS_FILES=$(find wasm js tools \( -name '*.js' -o -name '*.mjs' \) 2>/dev/null | sort || true)
    if [ -z "$JS_FILES" ]; then echo "SKIPPED: no JavaScript files"; fi
    for f in $JS_FILES; do node --check "$f"; done
    if [ -n "$(find wasm/js -name '*.js' 2>/dev/null || true)" ]; then tsc -p tools/lint/tsconfig.lint.json; fi
}

lint_go() {
    for tool in gofmt go gofumpt goimports staticcheck golangci-lint; do require_tool "$tool"; done
    out=$(gofmt -l go)
    test -z "$out"
    (cd go && go vet ./...)
    for tool in gofumpt goimports; do
      out=$("$tool" -l go)
      if [ -n "$out" ]; then printf '%s\n' "$out"; exit 1; fi
    done
    (cd go && staticcheck -tags ricemath_capi ./...)
    (cd go && golangci-lint run --build-tags ricemath_capi ./...)
}

lint_perl() {
    for tool in podchecker perlcritic perltidy; do require_tool "$tool"; done
    for f in $(find perl -type f -name '*.pm' | sort); do
      rc=0
      out=$(podchecker -warnings -warnings "$f" 2>&1) || rc=$?
      if [ "$rc" -ne 0 ] || printf '%s\n' "$out" | grep -q '^\*\*\* \(ERROR\|WARNING\)'; then
        printf '%s\n' "$out"
        exit 1
      fi
    done

    perl_bad=$(grep -rnE '##[[:space:]]*no[[:space:]]+critic' perl | grep -vE '## no critic \([A-Za-z]+::[A-Za-z:]+\) -- ' || true)
    if [ -n "$perl_bad" ]; then
      printf '%s\n' "$perl_bad"
      echo "a no critic line needs a named policy and ' -- reason'"
      exit 1
    fi
    find perl -type f \( -name '*.pm' -o -name '*.t' -o -name '*.pl' -o -name 'Makefile.PL' \) | sort | xargs perlcritic --profile perl/.perlcriticrc

    for f in $(find perl -type f \( -name '*.pm' -o -name '*.t' -o -name '*.pl' -o -name 'Makefile.PL' \) | sort); do
      perltidy --profile=perl/.perltidyrc -st "$f" | diff -u "$f" -
    done
}

lint_matlab() {
    for tool in mh_style mh_lint mh_metric gcc clang-tidy cppcheck mkoctfile; do require_tool "$tool"; done
    BAD_STYLE=$(grep -rn 'mh:ignore_style' matlab --include='*.m' | grep -v -e 'mh:ignore_style -- [^ ]' || true)
    BAD_JUSTIFY=$(grep -rn 'pragma Justify' matlab --include='*.m' | grep -v -E 'Justify\([a-z_]+, *"[^"]*", *"[^"]+"\)' || true)
    if [ -n "$BAD_STYLE$BAD_JUSTIFY" ]; then echo "lint exception without a reason: $BAD_STYLE $BAD_JUSTIFY"; exit 1; fi
    for mh in mh_style mh_lint; do
      "$mh" matlab
    done
    mh_metric --ci matlab

    MX_INC="-Icapi/include -Imatlab/src -Imatlab/generated -isystem $(mkoctfile -p OCTINCLUDEDIR)"
    gcc -std=c99 -Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer $MX_INC -c matlab/src/mex_core.c -o /dev/null
    clang-tidy --config-file=tools/lint/clang-tidy.yaml --quiet matlab/src/mex_core.c -- -std=c99 $MX_INC
    cppcheck --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c99 --quiet -Icapi/include -Imatlab/src -Imatlab/generated -I"$(mkoctfile -p OCTINCLUDEDIR)" matlab/src/mex_core.c
}

lint_excel() {
    for tool in tsc eslint prettier; do require_tool "$tool"; done
    tsc -p excel/tsconfig.json --noEmit
    [ -d "$JS_TOOLS/node_modules/@types/node" ] || fail "required Node module @types/node is missing"
    tsc --strict --noEmit --target ES2022 --module NodeNext --erasableSyntaxOnly --rewriteRelativeImportExtensions --verbatimModuleSyntax --noUncheckedIndexedAccess --types node --typeRoots "$JS_TOOLS/node_modules/@types" excel/tests/*.test.ts

    EXCEL_BAD=$(grep -rn 'eslint-disable' excel --include='*.ts' --include='*.js' --include='*.mjs' | grep -vE '// eslint-disable-next-line [@A-Za-z0-9_/-]+ -- [^[:space:]]' || true)
    if [ -n "$EXCEL_BAD" ]; then
      printf '%s\n' "$EXCEL_BAD"
      echo "eslint-disable needs a named rule and ' -- reason'"
      exit 1
    fi
    require_tool eslint
    [ -d "$JS_TOOLS/node_modules/typescript-eslint" ] || fail "required Node module typescript-eslint is missing"
    eslint --config excel/eslint.config.mjs --max-warnings 0 excel/src excel/tests
    require_tool prettier
    prettier --config excel/package.json --check excel
}

lint_excel_xll() {
    for tool in x86_64-w64-mingw32-gcc clang-tidy cppcheck; do require_tool "$tool"; done
    XLL_CC=x86_64-w64-mingw32-gcc
    XLL_SYSTEM=$("$XLL_CC" -print-sysroot)
    XLL_SYSTEM="${XLL_SYSTEM:-/usr}/$("$XLL_CC" -dumpmachine)/include"
    clang-tidy --config-file=excel-xll/.clang-tidy --quiet excel-xll/src/xll.c excel-xll/tests/harness.c -- --target=x86_64-w64-mingw32 -std=c11 -Icapi/include -Iexcel-xll/src -isystem "$XLL_SYSTEM"
    cppcheck --platform=win64 --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c11 --quiet -Icapi/include -Iexcel-xll/src excel-xll/src/xll.c excel-xll/tests/harness.c
}

lint_java() {
    for tool in javac javadoc; do require_tool "$tool"; done
    javac --release 22 -Xlint:all -Werror -d "$OUT/java/main" java/src/main/java/com/ricemath/steam/*.java
    javac --release 22 -Xlint:all -Werror -cp "$OUT/java/main" -d "$OUT/java/test" java/src/test/java/com/ricemath/steam/*.java
    javadoc -Xdoclint:all -Xwerror -quiet -d "$OUT/java/doc" java/src/main/java/com/ricemath/steam/*.java
}

lint_csharp() {
    for tool in dotnet; do require_tool "$tool"; done
    DOTNET_CLI_TELEMETRY_OPTOUT=1 DOTNET_NOLOGO=1 dotnet format whitespace csharp --folder --verify-no-changes
}

lint_ada() {
    for tool in gnatcheck; do require_tool "$tool"; done
    export GPR_PROJECT_PATH="${GPR_PROJECT_PATH:+$GPR_PROJECT_PATH:}/usr/share/gpr:/usr/local/share/gpr:$HOME/.local/share/gpr"
    # The test project includes examples and imports the library; list every source once.
    gnatcheck -j2 -P ada/tests/ricemath_steam_tests.gpr $(files ada '*.ads' '*.adb') \
        -rules -from="$PWD/ada/gnatcheck.rules"
}

lint_r() {
    for tool in Rscript; do require_tool "$tool"; done
    Rscript -e 'for (f in list.files("r", "[.]R$", recursive = TRUE, full.names = TRUE)) parse(f)' >/dev/null
    Rscript -e 'e <- new.env(); for (f in list.files("r/R", full.names = TRUE)) sys.source(f, e)
        x <- character(); codetools::checkUsageEnv(e, report = function(m) x <<- c(x, m), suppressLocalUnused = FALSE)
        x <- grep("no visible|C_", x, value = TRUE, invert = TRUE); cat(x, sep = ""); quit(status = length(x) > 0)'
}

lint_fortran() {
    for tool in gfortran; do require_tool "$tool"; done
    todo=$(files fortran 'src/*.f90')
    while [ -n "$todo" ]; do
        waiting=
        for f in $todo; do
            if ! gfortran -std=f2018 -ffree-line-length-none -Wall -Wextra -Werror -fsyntax-only -J "$OUT" -I "$OUT" "$f" 2>"$OUT/diagnostic"; then
                waiting="$waiting $f"
            fi
        done
        [ "$(echo $waiting)" != "$(echo $todo)" ] || { cat "$OUT/diagnostic" >&2; return 1; }
        todo=$waiting
    done
}

lint_cobol() {
    for tool in cobc; do require_tool "$tool"; done
    books=$(files cobol '*.cpy' | sed 's|/[^/]*$||; s|^|-I |' | sort -u)
    for f in $(files cobol '*.cbl' '*.cob'); do
        cobc -fsyntax-only -Wall $COBOL_FORM $books "$f"
    done
}

lint_kotlin() {
    for tool in javac kotlinc; do require_tool "$tool"; done
    javac --release 22 -d "$OUT/kotlin/java" java/src/main/java/com/ricemath/steam/*.java
    kotlinc -Werror -jvm-target 22 -cp "$OUT/kotlin/java" -d "$OUT/kotlin/main" kotlin/src/main/kotlin/com/ricemath/steam/kotlin/*.kt
    kotlinc -Werror -jvm-target 22 -cp "$OUT/kotlin/java:$OUT/kotlin/main" -d "$OUT/kotlin/test" kotlin/src/test/kotlin/*.kt
}

lint_php() {
    for tool in php bash; do require_tool "$tool"; done
    for f in php/src/*.php php/tests/*.php; do php -l "$f" >/dev/null; done
    bash -n php/gate.sh
}

lint_swift() {
    for tool in swiftc; do require_tool "$tool"; done
    for f in $(files swift '*.swift'); do swiftc -frontend -parse "$f"; done
}

lint_vb() {
    for tool in dotnet; do require_tool "$tool"; done
    DOTNET_CLI_TELEMETRY_OPTOUT=1 DOTNET_NOLOGO=1 dotnet format whitespace vb --folder --verify-no-changes
}

# At most two language checks run at once; collect every failure before returning.
collect() {
    if ! wait "$1"; then
        cat "$OUT/$2.txt"
        echo "lint: $2 has findings"
        touch "$OUT/red"
    fi
    echo "lint: $2 is done"
}

# Refill either free slot, so a slow checker cannot hold up the other languages.
pending=
running=0
drain() {
    remaining=
    for job in $pending; do
        pid=${job%%:*}
        name=${job#*:}
        if [ -f "$OUT/$name.done" ]; then
            collect "$pid" "$name"
            running=$((running - 1))
        else
            remaining="$remaining $job"
        fi
    done
    pending=$remaining
}

[ "${1-}" = --list ] || require_tool git
case "${1-}" in
    --all | --list) selected=$LANGUAGES ;;
    "") selected=$(changed | cut -d/ -f1 | sort -u) ;;
    *) selected=$* ;;
esac
for language in $LANGUAGES; do
    [ -d "$language" ] && printf '%s\n' $selected | grep -qx "$language" || continue
    if [ "${1-}" = --list ]; then echo "$language"; continue; fi
    function_name=$(printf '%s' "$language" | tr - _)
    while [ "$running" -ge 2 ]; do
        drain
        [ "$running" -lt 2 ] || sleep 0.05
    done
    (
        (set -e; lint_"$function_name") >"$OUT/$language.txt" 2>&1 &
        worker=$!
        status=0
        wait "$worker" || status=$?
        touch "$OUT/$language.done"
        exit "$status"
    ) &
    pending="$pending $!:$language"
    running=$((running + 1))
done
for job in $pending; do collect "${job%%:*}" "${job#*:}"; done
test ! -e "$OUT/red"
