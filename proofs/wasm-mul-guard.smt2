; Arithmetic lemma for the pinned Wasm multiplication division-check helper.
; Abstraction: product and quotient product are mathematical integers.
(set-logic QF_LIA)
(define-fun M () Int 18446744073709551616)
(define-fun L () Int (- 9223372036854775808))
(define-fun H () Int 9223372036854775807)
(declare-const a Int)
(declare-const b Int)
(declare-const exact Int)
(declare-const wrapped Int)
(declare-const k Int)
(declare-const quotientProduct Int)
(declare-const rem Int)
(declare-const quotientMatches Bool)
(define-fun in64 ((n Int)) Bool (and (<= L n) (<= n H)))
(define-fun absA () Int (ite (< a 0) (- a) a))
; Ordinary path excludes zero and -1; those are separate source guards.
(define-fun ordinary () Bool (and (in64 a) (in64 b) (distinct a 0) (distinct a (- 1))))
(define-fun wrapRelation () Bool (and (in64 wrapped) (= wrapped (+ exact (* k M)))))
; When the signed quotient equals b, its product equals the exact product.
; This is an explicit abstraction of the division semantics, not a solver
; proof of multiplication or quotient evaluation themselves.
(define-fun divisionRelation () Bool
 (and (= wrapped (+ quotientProduct rem))
      (< (- absA) rem) (< rem absA)
      (=> quotientMatches (= quotientProduct exact))))
; A wrapped result that passes the division check must be exact.
(push)
(assert (and ordinary wrapRelation divisionRelation quotientMatches))
(assert (distinct exact wrapped))
(check-sat)
(pop)
; Therefore an out-of-range exact product cannot pass.
(push)
(assert (and ordinary wrapRelation divisionRelation quotientMatches))
(assert (not (in64 exact)))
(check-sat)
(pop)
; A representable exact product is its unique signed-width residue.
(push)
(assert (and wrapRelation (in64 exact)))
(assert (distinct wrapped exact))
(check-sat)
(pop)
; The ordinary divide cannot invoke MIN/-1 or divide by zero.
(push)
(assert ordinary)
(assert (or (= a 0) (and (= wrapped L) (= a (- 1)))))
(check-sat)
(pop)
; -1 special path: negating b is out of range exactly when b is MIN.
(push)
(assert (in64 b))
(assert (distinct (not (in64 (- b))) (= b L)))
(check-sat)
(pop)
; Zero multiplier's exact result is zero, representable.
(push)
(assert (not (in64 0)))
(check-sat)
(pop)
; Division exception predicate: signed division of MIN by -1 has
; exact quotient 2^63. The quotient for this exceptional pair is out of range.
(push)
(assert (not (> (- L) H)))
(check-sat)
(pop)
; Mutation control: omit the remainder magnitude bound and wrap can pass.
(push)
(assert (and ordinary wrapRelation quotientMatches
 (= quotientProduct exact) (= wrapped (+ quotientProduct rem))
 (not (in64 exact))))
(check-sat)
(pop)
; Mutation control: omit the special -1 branch; MIN/-1 can reach div_s.
(push)
(assert (and (= wrapped L) (= a (- 1))))
(check-sat)
(pop)
; Nonvacuity: an ordinary exact product can satisfy all modeled relations.
(push)
(assert (and ordinary wrapRelation divisionRelation quotientMatches
 (= a 2) (= b 3) (= exact 6) (= wrapped 6)))
(check-sat)
(pop)
