step "Function pages: plain words"
python3 -I tools/check_plain_words.py
node --test tests/plain_words.mjs
