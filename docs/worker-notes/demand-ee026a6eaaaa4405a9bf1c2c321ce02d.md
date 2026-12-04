# STEAM-OWNER-FIX-ROOT-RELEASE-FILES

Add seed release files the root still lacks: `.zenodo.json`, a pinned CI workflow that runs `tools/gate.sh`, and a gate step that checks `CITATION.cff` and `.zenodo.json` with empty owner fields.

Keep existing `CITATION.cff` text. Downloads stay in `.github/workflows/gate-setup.sh`, not in `tools/gate.sh`. Prove filled-doi copies fail and the real files pass via `gate-prerequisites.mjs`. Then run `tools/gate.sh` until the last line is `GATE GREEN`.

No Python product code, no new root file outside the allowlist, no publish, no push.
