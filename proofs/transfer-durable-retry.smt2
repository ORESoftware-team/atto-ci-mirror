; Inductive single-key durable transfer model: arbitrary serialized retries.
; Atomic persistence of both balances + record + journal posting is assumed.
; A crash before commit leaves durable state unchanged. A crash after commit
; may suppress the reply but cannot undo the durable record.
(set-logic QF_LIA)
(declare-const d0 Int)
(declare-const c0 Int)
(declare-const d Int)
(declare-const c Int)
(declare-const n Int)
(declare-const amount Int)
(declare-const descriptor Int)
(declare-const req Int)
(declare-const payload Int)
(declare-const valid Bool)
(declare-const phase Int)
(define-fun M () Int 9223372036854775807)
(define-fun bounded ((v Int)) Bool (and (<= 0 v) (<= v M)))
(define-fun inv ((a Int) (b Int) (count Int) (money Int) (desc Int)) Bool
 (and (bounded d0) (bounded c0) (bounded a) (bounded b)
  (or (and (= count 0) (= money 0) (= desc 0) (= a d0) (= b c0))
      (and (= count 1) (> money 0) (= a (- d0 money)) (= b (+ c0 money))))))
(assert (and (<= 0 phase) (<= phase 2)))
; phase 0: crash before commit; 1: lose response after transaction; 2: normal response
(define-fun feasible () Bool (and valid (> req 0) (<= req d) (<= req (- M c))))
(define-fun commit () Bool (and (= n 0) feasible (distinct phase 0)))
(define-fun d1 () Int (ite commit (- d req) d))
(define-fun c1 () Int (ite commit (+ c req) c))
(define-fun n1 () Int (ite commit 1 n))
(define-fun amount1 () Int (ite commit req amount))
(define-fun desc1 () Int (ite commit payload descriptor))
(define-fun same () Bool (and (= req amount) (= payload descriptor)))
; 0 reject, 1 committed, 2 replay, 3 conflict, 4 no response/unknown effect.
(define-fun reply () Int (ite (distinct phase 2) 4
 (ite (= n 1) (ite same 2 3) (ite commit 1 0))))
; 1 base: every bounded initial state establishes invariant.
(push)
(assert (and (bounded d0) (bounded c0) (not (inv d0 c0 0 0 0))))
(check-sat)
(pop)
(assert (inv d c n amount descriptor))
; 2 induction: one step preserves invariant for arbitrarily many retries.
(push)
(assert (not (inv d1 c1 n1 amount1 desc1)))
(check-sat)
(pop)
; 3 conservation of total, mathematical ghost sum.
(push)
(assert (distinct (+ d1 c1) (+ d0 c0)))
(check-sat)
(pop)
; 4 committed payload immutable, no additional posting.
(push)
(assert (and (= n 1) (or commit (distinct d1 d) (distinct c1 c) (distinct n1 n)
 (distinct amount1 amount) (distinct desc1 descriptor))))
(check-sat)
(pop)
; 5 before-commit crash cannot change durable state.
(push)
(assert (and (= phase 0) (or (distinct d1 d) (distinct c1 c) (distinct n1 n)
 (distinct amount1 amount) (distinct desc1 descriptor))))
(check-sat)
(pop)
; 6 after-commit response loss retains exactly one durable posting.
(push)
(assert (and (= phase 1) commit
 (or (distinct reply 4) (distinct n1 1) (distinct amount1 req)
 (distinct desc1 payload) (distinct (- d d1) req) (distinct (- c1 c) req))))
(check-sat)
(pop)
; 7 acknowledged replay does not require feasibility again.
(push)
(assert (and (= phase 2) (= n 1) same (distinct reply 2)))
(check-sat)
(pop)
; 8 acknowledged conflicting command cannot be misreported as replay.
(push)
(assert (and (= phase 2) (= n 1) (not same) (distinct reply 3)))
(check-sat)
(pop)
; 9 normal fresh rejection or success matches admission.
(push)
(assert (and (= phase 2) (= n 0) (distinct reply (ite feasible 1 0))))
(check-sat)
(pop)
; SAT controls/witnesses: debit-only partial commit breaks invariant.
(push)
(assert (and commit (not (inv d1 c 1 req payload))))
(check-sat)
(pop)
; response loss followed by retry is possible and may lack funds to post again.
(push)
(assert (and (= phase 1) commit (> req d1)))
(check-sat)
(pop)
; absent key and feasible request can crash without commit.
(push)
(assert (and (= n 0) feasible (= phase 0) (= reply 4) (not commit)))
(check-sat)
(pop)
; mutation: consuming the key on rejection violates the invariant.
(push)
(assert (and (= n 0) (not feasible) (not (inv d c 1 0 payload))))
(check-sat)
(pop)
; mutation: duplicate posting despite an existing record violates invariant.
(push)
(assert (and (= n 1) feasible (not (inv (- d req) (+ c req) 1 amount descriptor))))
(check-sat)
(pop)
