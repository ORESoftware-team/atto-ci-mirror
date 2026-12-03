; Atomic confirmation abstraction: one operation, one evidence identity.
(set-logic QF_LIA)
(declare-const phase Int)
(declare-const posts Int)
(declare-const epoch Int)
(declare-const writer Int)
(declare-const evidence Bool)
(declare-const action Int)
; phase 0 pending, 1 dispatching, 2 uncertain, 3 confirmed, 4 rejected.
; actions 0 dispatch, 1 uncertain, 2 activate, 3 confirm, 4 reject, 5 rollback/replay/noop.
(define-fun inv ((p Int)(n Int)(e Int)) Bool
  (and (<= 0 p) (<= p 4) (> e 0)
       (= n (ite (= p 3) 1 0))))
(push)
(assert (not (inv 0 0 1)))
(check-sat)
(pop)
(assert (inv phase posts epoch))
(assert (and (<= 0 action) (<= action 5)))
(define-fun live () Bool (= writer epoch))
(define-fun resolvable () Bool (and live evidence (or (= phase 1) (= phase 2))))
(define-fun confirmed () Bool (and (= action 3) resolvable))
(define-fun rejected () Bool (and (= action 4) resolvable))
(define-fun next-phase () Int
  (ite confirmed 3 (ite rejected 4
    (ite (and (= action 0) live (= phase 0)) 1
      (ite (and (or (= action 2) (and (= action 1) live)) (= phase 1)) 2 phase)))))
(define-fun next-posts () Int (+ posts (ite confirmed 1 0)))
(define-fun next-epoch () Int (+ epoch (ite (= action 2) 1 0)))
; Inductive exactly-one-post iff confirmed.
(push)
(assert (not (inv next-phase next-posts next-epoch)))
(check-sat)
(pop)
; Fencing: stale writer cannot change phase or postings (activation is separately trusted).
(push)
(assert (and (not live) (not (= action 2))))
(assert (or (not (= next-phase phase)) (not (= next-posts posts))))
(check-sat)
(pop)
; Terminal state is immutable, including across activation.
(push)
(assert (or (= phase 3) (= phase 4)))
(assert (or (not (= next-phase phase)) (not (= next-posts posts))))
(check-sat)
(pop)
; Rollback/replay has no durable effect.
(push)
(assert (= action 5))
(assert (or (not (= next-phase phase)) (not (= next-posts posts)) (not (= next-epoch epoch))))
(check-sat)
(pop)
; No confirmation without evidence.
(push)
(assert (not evidence))
(assert (> next-posts posts))
(check-sat)
(pop)
; Mutation: terminal replay allowed to post again.
(push)
(assert (= phase 3))
(assert (and (= action 3) live evidence))
(assert (not (inv 3 (+ posts 1) epoch)))
(check-sat)
(pop)
; Mutation: confirmation ignores epoch.
(push)
(assert (and (= phase 1) evidence (not live) (= action 3)))
(assert (not (= (+ posts 1) posts)))
(check-sat)
(pop)
; Mutation: rejection posts financial amount.
(push)
(assert rejected)
(assert (not (inv 4 (+ posts 1) epoch)))
(check-sat)
(pop)
