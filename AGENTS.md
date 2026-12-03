# Atto Holdings engineering charter

- Rust 2024 is the only implementation language; no Python source, runtime, package manager or scripts. TOML, YAML, Markdown, SQL, HTML and CSS are allowed as declarative assets. Shell is limited to build/CI glue. Atto source is deferred.
- All products are simulation-only; no real funds, custody, lending, card issuance, investment advice, production credentials or public claims of banking authorization. Live services require independent legal, security and board approval.
- Money uses checked integer minor units and explicit currency/asset identifiers; no floating point in accounting. Journal postings must balance by entity and asset, be atomic, idempotent and append-only. Reconcile external balances before production.
- No hidden administrative paths. Apply least privilege, explicit authorization, auditable lawful restrictions, secret isolation, and independent security review. Never store customer data or private keys in Git.
- Require meaningful unit, negative, property, concurrency and integration tests as applicable; distinguish bounded verification from proof. Never treat skipped or absent CI as passing.
- Pin dependencies, review supply chain, use Cargo.lock for reproducible builds, run fmt, clippy and tests. Resolve conflicts semantically. Never mirror secrets, customer data, or production configuration.
- Lending prototype: USD 20,000–50,000 inclusive, aggregate equity commitment no more than 100 basis points across affiliates, optional debt-only; no live origination.
