# Wide arithmetic qualification v1 (proposed)

Tracks #48. Reference: atto-holdings/ah-financial-core.rs#17. Synthetic only.

## Semantics

U256 and U512 are unsigned fixed-width values. Addition, subtraction and multiplication reject results outside the destination range; no silent modulo semantics. Widening multiplication of two U256 produces the exact U512 product. For mul_div(a,b,d), reject d=0 first; otherwise compute p=a*b in U512, q=floor(p/d), r=p-q*d, 0<=r<d. Reject q>=2^256 even if r fits. Nonnegative signed i128 conversion is exact; reverse conversion rejects values >=2^127. No floating point or host numeric coercion.

Wire: 32 or 64 bytes, unsigned network order, exact length including leading zero bytes. U256 decimal is ASCII digits only, zero spelled 0, no leading zeros, signs or whitespace; maximum 78 digits and numeric range <=2^256-1. U512 decimal is not a v1 requirement. Distinguish overflow, underflow, zero divisor and invalid encoding in the observable contract; do not assume a particular language syntax until the language specification is approved.

## Evidence

Use independent arbitrary-precision oracle vectors and pinned source hashes. Require nonzero high limbs, cross-limb carries/borrows, max*max, divisor zero, divisor one, q overflow, exact/nonexact division, 2^127 bridge and malformed decimal/byte lengths. Never derive the expected answer using the backend being qualified.

Record compiler commit, source hash, emitted artifact hash, execution mode, result/error for each case, and expected result. Report native scalar, compiler-lowered limbs, explicit portable library or unsupported separately. JVM/Java, JavaScript, LLVM O0/O2, Rust-emitted Wasm, Forge, Cranelift and .NET NativeAOT must execute actual emitted guest artifacts. Host-side arithmetic alone is not a guest pass. Missing, skipped, timeout or wrong-artifact runs cannot pass. Test at least one altered expected answer and one intentional wrong arithmetic implementation.

Require exact wire bytes, not only a returned success sentinel. Compare result, status and remainder; reject unsupported or untested claims explicitly. Formal obligations must link carry/borrow, product and division invariants to actual implementation, not merely ideal integers.

This document proposes a qualification contract, not an implementation or evidence of any wide guest execution.
