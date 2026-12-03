#!/usr/bin/env bash
set -euo pipefail
z3 -version
sha256sum formal/identity-retention.smt2
output="$(z3 -T:30 -smt2 formal/identity-retention.smt2)"
printf '%s\n' "$output"
expected="$(printf '%s\n' \
'P01 occupied identities retained' unsat \
'P02 no new duplicate identity' unsat \
'P03 no allocation on rejected admission' unsat \
'P04 full table cannot admit' unsat \
'P05 known identity cannot be admitted as fresh' unsat \
'P06 no admission with pending effect' unsat \
'P07 zero identity cannot be admitted' unsat \
'P08 admitted record uses empty slot' unsat \
'N01 overwrite mutation can destroy retained identity' sat \
'N02 omitting busy guard permits competing pending effect' sat)"
test "$output" = "$expected"
echo 'IDENTITY_ADMISSION_MODEL_PASS 8 UNSAT 2 SAT'
