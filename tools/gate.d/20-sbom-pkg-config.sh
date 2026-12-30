step "parts list (SBOM) and pkg-config file of the C library"
sbom_dir=$(mktemp -d)
python3 -I tools/make_sbom.py ricemath-steam-capi "$sbom_dir/capi.cdx.json"
test -s "$sbom_dir/capi.cdx.json"
pc_dir=$(mktemp -d)
mkdir -p "$pc_dir/include" "$pc_dir/lib"
cp capi/include/*.h "$pc_dir/include/"
cp target/release/libricemath_steam_capi.so "$pc_dir/lib/"
python3 -I tools/c_pkg_config.py "$pc_dir" ricemath_steam_capi
PKG_CONFIG_PATH="$pc_dir/lib/pkgconfig" pkg-config --exists ricemath_steam_capi
# shellcheck disable=SC2046
cc -std=c99 -Wall -Wextra -Werror -pedantic capi/examples/example.c \
  $(PKG_CONFIG_PATH="$pc_dir/lib/pkgconfig" pkg-config --cflags --libs ricemath_steam_capi) \
  -o "$pc_dir/example"
LD_LIBRARY_PATH="$pc_dir/lib" "$pc_dir/example" > /dev/null
