# Economic attack simulation harness

The `creator-keys` integration test `creator-keys/tests/simulation/mod.rs`
replays five adversarial strategies against the production curve and fee
arithmetic:

- sandwich trading;
- wash trading;
- reward farming;
- buying keys to vote and immediately unwinding; and
- attempting to drain the reserve.

The harness uses a fixed LCG and prints the seed, sequence count, aggregate
P&L, risk taken, and largest reserve movement. The pull-request run uses 64
sequences per strategy. Re-run the exact corpus with:

```bash
cargo test -p creator-keys --test simulation -- --nocapture
```

The invariant is that an adversary cannot make positive P&L without an
explicitly weakened economic parameter, and that the reserve never becomes
negative. The `weakened_*` tests are deliberate mutation checks: they document
that the harness fails to accept an unsafe incentive configuration rather than
silently passing it.
