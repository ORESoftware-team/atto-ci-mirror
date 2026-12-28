# atto-ci-mirror

Mirror harness for atto-lang repos. PR head trees are pushed here as
`mirror/<repo>-<pr>` branches so GitHub Actions runs with this org's
minutes instead of atto-lang's. No source changes are made in the
source repos; this repo only executes their existing test suites.
