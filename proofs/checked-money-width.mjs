// Shared mathematical contract, not an implementation-refinement proof.
// Usage: node proofs/checked-money-width.mjs 32|64|128 > proof.smt2
const w = Number(process.argv[2]);
if (![32, 64, 128].includes(w) || String(w) !== process.argv[2] || process.argv.length !== 3)
  throw new Error("expected exactly one width: 32, 64, 128");
let s = `(set-logic QF_BV)
(declare-const a (_ BitVec ${w}))
(declare-const b (_ BitVec ${w}))
(declare-const same Bool)
(define-fun radd () (_ BitVec ${w}) (bvadd a b))
(define-fun rsub () (_ BitVec ${w}) (bvsub a b))
(define-fun sign ((v (_ BitVec ${w}))) (_ BitVec 1) ((_ extract ${w-1} ${w-1}) v))
(define-fun wa () (_ BitVec ${w+1}) (bvadd ((_ sign_extend 1) a) ((_ sign_extend 1) b)))
(define-fun ws () (_ BitVec ${w+1}) (bvsub ((_ sign_extend 1) a) ((_ sign_extend 1) b)))
(define-fun addfits () Bool (= wa ((_ sign_extend 1) radd)))
(define-fun subfits () Bool (= ws ((_ sign_extend 1) rsub)))
(define-fun addok () Bool (not (and (= (sign a) (sign b)) (distinct (sign a) (sign radd)))))
(define-fun subok () Bool (not (and (distinct (sign a) (sign b)) (distinct (sign a) (sign rsub)))))
(define-fun acceptAdd () Bool (and same addok))
(define-fun acceptSub () Bool (and same subok))
`;
const checks = [
  "(distinct addfits addok)",
  "(distinct subfits subok)",
  "(distinct acceptAdd (and same addfits))",
  "(distinct acceptSub (and same subfits))",
  "(and (not same) (or acceptAdd acceptSub))",
  `(and (= b (_ bv0 ${w})) (or (not addfits) (distinct radd a)))`,
  `(and (= a b) (or (not subfits) (distinct rsub (_ bv0 ${w}))))`,
  "(not addfits)",
  "(not subfits)",
  "(and (not same) addfits)"
];
for (const c of checks) s += `(push)\n(assert ${c})\n(check-sat)\n(pop)\n`;
process.stdout.write(s);
