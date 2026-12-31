step "assistant catalogue: examples, search questions and packaged resource"
export RICEMATH_STEAM_LIB="$PWD/target/release/libricemath_steam_capi.so"
PYTHONPATH=python python3 tools/check_assistant.py pyrmathsteam --self-test
PYTHONPATH=python python3 tools/check_assistant.py pyrmathsteam
nice -n 10 rustc --edition=2024 -D warnings --test tests/tool_present/assistant_resource.rs -o target/assistant-resource-tests
PYTHONPATH=python target/assistant-resource-tests
# The wheel environment is prepared by the Python gate step, when maturin is present.
if [ -x target/wheel-venv/bin/python ]; then
    env -u RICEMATH_STEAM_LIB -u PYTHONPATH target/wheel-venv/bin/python tools/check_assistant.py pyrmathsteam
    env -u RICEMATH_STEAM_LIB -u PYTHONPATH ASSISTANT_PYTHON=target/wheel-venv/bin/python target/assistant-resource-tests
fi
