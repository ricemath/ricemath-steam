# STEAM-OWNER-FIX-ROOT-RELEASE-FILES

Add seed release files the root still lacks: `.zenodo.json`, a pinned CI workflow that runs `tools/gate.sh`, and a gate step that checks `CITATION.cff` and `.zenodo.json` with empty owner fields.

Keep existing `CITATION.cff` text. Downloads stay in `.github/workflows/gate-setup.sh`, not in `tools/gate.sh`. Prove filled-doi copies fail and the real files pass via `gate-prerequisites.mjs`. Then run `tools/gate.sh` until the last line is `GATE GREEN`.

No Python product code, no new root file outside the allowlist, no publish, no push.

Tried: read CITATION.cff (owner fields already absent), gate.sh prerequisite and pin steps, gate-prerequisites.mjs. mh_style prints MISS_HIT 0.9.44. The only --manifest-path is capi/Cargo.toml. The rust-toolchain action hash is truncated in the packet (`1.100.1`); next is resolve that pin, then write the four files and the gate step.

Wrote .zenodo.json, ci.yml, gate-setup.sh, the release-files step, and prerequisite tests. Rust-toolchain pin is master HEAD df2a88e9fe4098bad09cb42c3dec7187f15861fc (2026-11-14); the packet lost that hash. node --test gate-prerequisites.mjs: 53 pass. Next: tools/gate.sh.

First gate run failed before the new step: rustup cannot write /home/kevin/.rustup/tmp, and the stable toolchain lacks the windows-gnu target. Rerun with RUSTUP_HOME=/tmp/steam-rustup2 pointing stable at the installed 1.100.1 toolchain that already has the targets.
- 2026-12-04T18:26:41Z launcher: no commit for 60 s; 90 s elapsed. Files changed so far: docs/worker-notes/demand-ee026a6eaaaa4405a9bf1c2c321ce02d.md.
- 2026-12-04T18:27:41Z launcher: no commit for 60 s; 150 s elapsed. Files changed so far: docs/worker-notes/demand-ee026a6eaaaa4405a9bf1c2c321ce02d.md.
- 2026-12-04T18:28:42Z launcher: no commit for 60 s; 211 s elapsed. Files changed so far: docs/worker-notes/demand-ee026a6eaaaa4405a9bf1c2c321ce02d.md.
- 2026-12-04T18:29:43Z launcher: no commit for 60 s; 273 s elapsed. Files changed so far: docs/worker-notes/demand-ee026a6eaaaa4405a9bf1c2c321ce02d.md.
- 2026-12-04T18:30:47Z launcher: no commit for 60 s; 337 s elapsed. Files changed so far: docs/worker-notes/demand-ee026a6eaaaa4405a9bf1c2c321ce02d.md.
- 2026-12-04T18:31:48Z launcher: no commit for 60 s; 397 s elapsed. Files changed so far: docs/worker-notes/demand-ee026a6eaaaa4405a9bf1c2c321ce02d.md.
- 2026-12-04T18:32:50Z launcher: no commit for 60 s; 460 s elapsed. Files changed so far: docs/worker-notes/demand-ee026a6eaaaa4405a9bf1c2c321ce02d.md.
- 2026-12-04T18:33:51Z launcher: no commit for 60 s; 520 s elapsed. Files changed so far: docs/worker-notes/demand-ee026a6eaaaa4405a9bf1c2c321ce02d.md.
- 2026-12-04T18:34:53Z launcher: no commit for 60 s; 582 s elapsed. Files changed so far: docs/worker-notes/demand-ee026a6eaaaa4405a9bf1c2c321ce02d.md.
- 2026-12-04T18:35:54Z launcher: no commit for 60 s; 643 s elapsed. Files changed so far: docs/worker-notes/demand-ee026a6eaaaa4405a9bf1c2c321ce02d.md.
- 2026-12-04T18:36:55Z launcher: no commit for 61 s; 705 s elapsed. Files changed so far: docs/worker-notes/demand-ee026a6eaaaa4405a9bf1c2c321ce02d.md.
- 2026-12-04T18:37:57Z launcher: no commit for 60 s; 767 s elapsed. Files changed so far: docs/worker-notes/demand-ee026a6eaaaa4405a9bf1c2c321ce02d.md.
- 2026-12-04T18:38:58Z launcher: no commit for 60 s; 827 s elapsed. Files changed so far: docs/worker-notes/demand-ee026a6eaaaa4405a9bf1c2c321ce02d.md.
- 2026-12-04T18:39:59Z launcher: no commit for 60 s; 889 s elapsed. Files changed so far: docs/worker-notes/demand-ee026a6eaaaa4405a9bf1c2c321ce02d.md.
- 2026-12-04T18:41:00Z launcher: no commit for 60 s; 949 s elapsed. Files changed so far: docs/worker-notes/demand-ee026a6eaaaa4405a9bf1c2c321ce02d.md.
- 2026-12-04T18:42:01Z launcher: no commit for 60 s; 1011 s elapsed. Files changed so far: docs/worker-notes/demand-ee026a6eaaaa4405a9bf1c2c321ce02d.md.
- 2026-12-04T18:43:02Z launcher: no commit for 60 s; 1071 s elapsed. Files changed so far: docs/worker-notes/demand-ee026a6eaaaa4405a9bf1c2c321ce02d.md.
- 2026-12-04T18:44:03Z launcher: no commit for 60 s; 1132 s elapsed. Files changed so far: docs/worker-notes/demand-ee026a6eaaaa4405a9bf1c2c321ce02d.md.
- 2026-12-04T18:45:06Z launcher: no commit for 60 s; 1195 s elapsed. Files changed so far: docs/worker-notes/demand-ee026a6eaaaa4405a9bf1c2c321ce02d.md.
- 2026-12-04T18:46:07Z launcher: no commit for 61 s; 1256 s elapsed. Files changed so far: docs/worker-notes/demand-ee026a6eaaaa4405a9bf1c2c321ce02d.md.
- 2026-12-04T18:47:10Z launcher: no commit for 62 s; 1319 s elapsed. Files changed so far: docs/worker-notes/demand-ee026a6eaaaa4405a9bf1c2c321ce02d.md.
- 2026-12-04T18:50:15Z launcher: no commit for 61 s; 1504 s elapsed. Files changed so far: .github/workflows/gate-setup.sh, .zenodo.json, docs/worker-notes/demand-ee026a6eaaaa4405a9bf1c2c321ce02d.md, tools/gate.sh.
- 2026-12-04T18:52:52Z launcher: no commit for 60 s; 1661 s elapsed. Files changed so far: .github/workflows/ci.yml, .github/workflows/gate-prerequisites.mjs, .github/workflows/gate-setup.sh, .zenodo.json, docs/worker-notes/demand-ee026a6eaaaa4405a9bf1c2c321ce02d.md, tools/gate.sh.
- 2026-12-04T18:53:52Z launcher: no commit for 60 s; 1722 s elapsed. Files changed so far: .github/workflows/ci.yml, .github/workflows/gate-prerequisites.mjs, .github/workflows/gate-setup.sh, .zenodo.json, docs/worker-notes/demand-ee026a6eaaaa4405a9bf1c2c321ce02d.md, tools/gate.sh.
- 2026-12-04T18:55:26Z launcher: no commit for 61 s; 1815 s elapsed. Files changed so far: .github/workflows/ci.yml, .github/workflows/gate-prerequisites.mjs, .github/workflows/gate-setup.sh, .zenodo.json, docs/worker-notes/demand-ee026a6eaaaa4405a9bf1c2c321ce02d.md, tools/gate.sh.
- 2026-12-04T18:56:28Z launcher: no commit for 60 s; 1877 s elapsed. Files changed so far: .github/workflows/ci.yml, .github/workflows/gate-prerequisites.mjs, .github/workflows/gate-setup.sh, .zenodo.json, docs/worker-notes/demand-ee026a6eaaaa4405a9bf1c2c321ce02d.md, tools/gate.sh.
- 2026-12-04T18:57:29Z launcher: no commit for 60 s; 1938 s elapsed. Files changed so far: .github/workflows/ci.yml, .github/workflows/gate-prerequisites.mjs, .github/workflows/gate-setup.sh, .zenodo.json, docs/worker-notes/demand-ee026a6eaaaa4405a9bf1c2c321ce02d.md, tools/gate.sh.
