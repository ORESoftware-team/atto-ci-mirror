# Sequential payment histories (candidate)

Extend the existing 270-decision amount parity pilot with 384 ordered histories: six starting histories, eight commands, and eight following commands. The complete original input history is compiled into the guest; guest-computed values feed subsequent transitions. The Rust oracle calls the exact existing payment snapshot's begin and resolve, not a duplicated formula. Compare every selected resulting amount or rejection and all five final balances using injective base-32 encoding over the declared bounded domain. The expected value is used only by the host comparison, not injected into guest source. No host imports. Compile each history and execute emitted Wasm, require zero panic code and exact return.

The initial scope includes fresh operation IDs and confirmed effects only. No full stateful actor, receipt identity replay, uncertainty, durable recovery, i128 limits or actual financial effects are qualified. The source snapshot and original 270-case workflow remain unchanged. Counts are intended until executed CI is verified. Simulation only.

Integration note: preserve the updated main README and all prior scalar qualification. The current merged preview must execute both the original 270 decisions and the 384 sequential histories.
