#!/usr/bin/env bash
# Gate of the PHP package: build the C library, check the generated files, run the tests.
set -euo pipefail
cd "$(dirname "$0")/.."
command -v php >/dev/null 2>&1 || { echo "SKIPPED: PHP: php is not installed, nothing was tested"; exit 0; }
php -r 'if (PHP_VERSION_ID < 80200) { fwrite(STDERR, "php/gate.sh: ERROR: PHP is older than 8.2\n"); exit(1); }'
php -r 'if (!extension_loaded("ffi")) { fwrite(STDERR, "php/gate.sh: ERROR: the PHP extension ffi is not loaded\n"); exit(1); }'

cargo build --release --offline --locked -p ricemath-steam-capi
lib="$PWD/target/release/libricemath_steam_capi.so"
test -f "$lib"

python3 -I tools/gen_php.py --check
for f in php/src/*.php php/tests/*.php; do php -l "$f" >/dev/null; done
bash -n php/gate.sh

# The replay reads the data that the Java tests read: tests/fixtures/ and tests/data/.
for t in coverage replay errors loader page; do
  echo "php/tests/$t.php"
  RICEMATH_STEAM_LIB="$lib" php -d ffi.enable=1 "php/tests/$t.php"
done
echo "PHP: all tests passed"
