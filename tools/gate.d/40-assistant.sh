step "assistant catalogue: examples, search questions and packaged resource"
export RICEMATH_STEAM_LIB="$PWD/target/release/libricemath_steam_capi.so"
PYTHONPATH=python python3 tools/check_assistant.py pyrmathsteam --self-test
PYTHONPATH=python python3 tools/check_assistant.py pyrmathsteam
# The wheel environment is prepared by the Python gate step, when maturin is present.
if [ -x target/wheel-venv/bin/python ]; then
    env -u RICEMATH_STEAM_LIB -u PYTHONPATH target/wheel-venv/bin/python tools/check_assistant.py pyrmathsteam
fi
