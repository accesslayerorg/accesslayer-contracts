# Economic attack simulation report

Reference run: seed `0x1328_2026`, 64 sequences per strategy, 320 total
sequences.

| Strategy | Aggregate P&L | Risk taken |
| --- | ---: | ---: |
| Sandwich | -12,310 | 252,452 |
| Wash trading | -45,084 | 776,264 |
| Reward farming | -11,542 | 253,839 |
| Governance buy-and-vote | -14,586 | 251,125 |
| Drain the reserve | -328,240 | 64,328,240 |

The run is reproducible with:

```bash
cargo test -p creator-keys --test simulation -- --nocapture
```

The test prints the report on every run. The nightly workflow repeats the same
seed with 1,024 sequences per strategy. If a strategy becomes profitable or a
sequence makes the reserve negative, the test fails and the printed seed and
strategy provide the starting point for replay.
