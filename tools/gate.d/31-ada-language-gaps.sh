step "Ada: optional C API registry, batch, statistics and whole-state replay"
gprbuild -P ada/tests/c_api_tests.gpr -XRICEMATH_ADA_OBJ="$PWD/target/ada-c-api" -j2 -q
target/ada-c-api/c-api/c_api_replay
