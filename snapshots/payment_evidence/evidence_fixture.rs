//! Public synthetic signature fixture; OpenSSL is a test-only provider.
use ah_crypto::{
    DisabledVerifier, Verifier,
    evidence::{Decision, Error, Receipt, ScopedVerifier},
};
use std::{
    fs,
    path::PathBuf,
    process::Command,
    sync::atomic::{AtomicUsize, Ordering},
};

const PLAN_HEX: &str = "41482d5041594d454e542d504c414e2d56310000000000000000010000000000000002000000000000000300000000000000010100000000000000000000000000000007000000000000000a00000003fffffffffffffffffffffffffffffff9000000000000000b0000000300000000000000000000000000000007";
const SIGNATURE_HEX: &str = "df04788ebef3f6ac48f9791530ed59e9a37e618c2368169f64a45b8fad29c95b92c128484cf70114cbd6c4d609957bef71bc96bead6bc6626cb6a0148ed1f108";
const PUBLIC_KEY: &str = "-----BEGIN PUBLIC KEY-----\nMCowBQYDK2VwAyEAKkCjKqWkHXOPBxyacYNbgFRFYoOKXx2unDzIcXYhdag=\n-----END PUBLIC KEY-----\n";

fn hex(value: &str) -> Vec<u8> {
    value
        .as_bytes()
        .chunks_exact(2)
        .map(|pair| u8::from_str_radix(std::str::from_utf8(pair).unwrap(), 16).unwrap())
        .collect()
}

struct Scratch(PathBuf);
impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

struct TestOpenSsl;

impl Verifier for TestOpenSsl {
    fn verify(&self, message: &[u8], signature: &[u8]) -> Result<(), ah_crypto::Error> {
        static COUNTER: AtomicUsize = AtomicUsize::new(0);
        let path = std::env::temp_dir().join(format!(
            "ah-evidence-test-{}-{}",
            std::process::id(),
            COUNTER.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&path).map_err(|_| ah_crypto::Error::Unavailable)?;
        let dir = Scratch(path);
        for (name, data) in [
            ("public.pem", PUBLIC_KEY.as_bytes()),
            ("message", message),
            ("signature", signature),
        ] {
            fs::write(dir.0.join(name), data).map_err(|_| ah_crypto::Error::Unavailable)?;
        }
        let out = Command::new("openssl")
            .current_dir(&dir.0)
            .args([
                "pkeyutl",
                "-verify",
                "-pubin",
                "-inkey",
                "public.pem",
                "-rawin",
                "-in",
                "message",
                "-sigfile",
                "signature",
            ])
            .output()
            .map_err(|_| ah_crypto::Error::Unavailable)?;
        if out.status.success() {
            Ok(())
        } else {
            Err(ah_crypto::Error::InvalidSignature)
        }
    }
}

fn receipt(plan: &[u8]) -> Receipt<'_> {
    Receipt {
        entity: 1,
        key_id: 9,
        evidence_id: 500,
        decision: Decision::Confirmed,
        plan,
        provider_reference: b"synthetic-provider-0001",
    }
}

#[test]
fn real_signature_binds_plan_scope_decision_and_receipt() {
    let plan = hex(PLAN_HEX);
    let sig = hex(SIGNATURE_HEX);
    let v = ScopedVerifier::new(1, 9, &TestOpenSsl).unwrap();
    let r = receipt(&plan);
    assert_eq!(v.verify(&plan, r, &sig).unwrap().receipt(), r);
    let mut altered = plan.clone();
    altered[30] ^= 1;
    assert_eq!(
        v.verify(&plan, receipt(&altered), &sig).unwrap_err(),
        Error::PlanMismatch
    );
    assert_eq!(
        v.verify(&altered, receipt(&altered), &sig).unwrap_err(),
        Error::Provider(ah_crypto::Error::InvalidSignature)
    );
    for changed in [
        Receipt {
            evidence_id: 501,
            ..r
        },
        Receipt {
            decision: Decision::DefinitivelyFailed,
            ..r
        },
        Receipt {
            provider_reference: b"changed",
            ..r
        },
    ] {
        assert_eq!(
            v.verify(&plan, changed, &sig).unwrap_err(),
            Error::Provider(ah_crypto::Error::InvalidSignature)
        );
    }
    assert_eq!(
        v.verify(&plan, Receipt { entity: 2, ..r }, &sig)
            .unwrap_err(),
        Error::ScopeMismatch
    );
    assert_eq!(
        v.verify(&plan, Receipt { key_id: 8, ..r }, &sig)
            .unwrap_err(),
        Error::ScopeMismatch
    );
    let mut changed_sig = sig.clone();
    changed_sig[0] ^= 1;
    assert_eq!(
        v.verify(&plan, r, &changed_sig).unwrap_err(),
        Error::Provider(ah_crypto::Error::InvalidSignature)
    );
    assert_eq!(v.verify(&plan, r, &sig[..63]).unwrap_err(), Error::Invalid);
    assert_eq!(
        ScopedVerifier::new(1, 9, &DisabledVerifier)
            .unwrap()
            .verify(&plan, r, &sig)
            .unwrap_err(),
        Error::Provider(ah_crypto::Error::Unavailable)
    );
}
