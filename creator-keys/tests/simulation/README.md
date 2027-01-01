# Economic Attack Simulation Harness

This directory contains a seeded, multi-agent simulation harness for the creator-keys contracts. It exercises the live contract logic with scripted adversaries to surface economic exploits that unit tests cannot see.

## Strategies

Each strategy is an agent that runs against the current contracts and reports its profit/loss and the protocol reserve change:

- **Sandwich** - buys and sells around a trade to extract value from the curve.
- **Wash trading** - cycles buy/sell orders to inflate volume and claim incentives.
- **Reward farming** - stakes and unstakes to maximize reward emissions relative to capital at risk.
- **Governance buy-and-vote** - acquires governance weight cheaply and votes on proposals that benefit the attacker.
- **Drain-the-reserve** - attempts to exhaust the protocol reserve through repeated extraction.

## Running

The harness is executed through the test runner. Every run prints the seed used so a failure can be replicated exactly:

```bash
npm run test:simulation
```

To reproduce a specific run, pass the seed printed by the previous execution:

```bash
SIMULATION_SEED=<seed> npm run test:simulation
```

The nightly job runs the same harness with a larger iteration count than the pull request run:

```bash
SIMULATION_ITERATIONS=10000 npm run test:simulation
```

The pull request run uses a smaller default iteration count so it finishes within the CI time limit.

## Output

Each sequence reports:

- **Profit / loss per agent** - the net value extracted or lost by each strategy.
- **Protocol reserve change** - the difference in reserve balance before and after the sequence.
- **Solvency status** - whether the reserve remains solvent after every sequence.

A readable report artifact is written to `tests/simulation/report.md` and is uploaded by CI. It includes the most profitable sequence found and the exact steps to reproduce it.

## Failure Conditions

- An adversary profits beyond the documented tolerance without taking risk.
- The reserve is insolvent after any sequence.
- A deliberately weakened fee setting makes the suite fail.

The tolerance is documented in the harness configuration and is expressed as a percentage of the agent's committed capital. Profits within tolerance are reported but do not fail the suite.

## Seeded Reproducibility

All randomness is derived from a single seed. The same seed always produces the same agent sequences, profits, losses, and reserve changes. The seed is printed at the start of every run and recorded in the report artifact.
