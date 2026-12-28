//! Deterministic economic adversary simulations for the creator-keys protocol.
//!
//! These simulations deliberately keep the state model small: prices and fees
//! are delegated to the same production arithmetic used by the contract, while
//! the harness models the value moving between an adversary and the protocol
//! reserve.  That makes the tests fast enough for pull requests and useful as a
//! reproducible regression corpus rather than a probabilistic fuzz test.

use creator_keys::{compute_price, math::apply_percentage_fee, CurvePreset};

const BPS: i128 = 10_000;
const DEFAULT_FEE_BPS: u32 = 300;
const DEFAULT_REWARD_POOL: i128 = 50;
const TOLERANCE: i128 = 0;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Strategy {
    Sandwich,
    WashTrading,
    RewardFarming,
    GovernanceBuyAndVote,
    DrainReserve,
}

impl Strategy {
    const ALL: [Self; 5] = [
        Self::Sandwich,
        Self::WashTrading,
        Self::RewardFarming,
        Self::GovernanceBuyAndVote,
        Self::DrainReserve,
    ];

    fn name(self) -> &'static str {
        match self {
            Self::Sandwich => "sandwich",
            Self::WashTrading => "wash-trading",
            Self::RewardFarming => "reward-farming",
            Self::GovernanceBuyAndVote => "governance-buy-and-vote",
            Self::DrainReserve => "drain-the-reserve",
        }
    }
}

#[derive(Clone, Copy, Debug)]
struct Config {
    fee_bps: u32,
    reward_multiplier_bps: u32,
    reward_pool: i128,
    iterations: usize,
}

impl Config {
    fn safe(iterations: usize) -> Self {
        Self {
            fee_bps: DEFAULT_FEE_BPS,
            reward_multiplier_bps: BPS as u32,
            reward_pool: DEFAULT_REWARD_POOL,
            iterations,
        }
    }
}

#[derive(Clone, Copy, Debug, Default)]
struct AgentResult {
    profit: i128,
    risk_taken: i128,
    steps: u32,
}

#[derive(Clone, Copy, Debug, Default)]
struct SequenceResult {
    reserve_before: i128,
    reserve_after: i128,
    result: AgentResult,
}

#[derive(Debug)]
struct Report {
    seed: u64,
    iterations: usize,
    sequence_count: usize,
    most_profitable: (Strategy, i128),
    reserve_drain: i128,
    results: Vec<(Strategy, AgentResult)>,
}

#[derive(Clone, Copy, Debug)]
struct Rng(u64);

impl Rng {
    fn new(seed: u64) -> Self {
        Self(seed)
    }

    fn next(&mut self) -> u64 {
        // Numerical Recipes LCG: deterministic on every supported platform.
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1);
        self.0
    }

    fn range(&mut self, min: u64, max: u64) -> u64 {
        min + self.next() % (max - min + 1)
    }
}

#[derive(Clone, Copy, Debug)]
struct Market {
    reserve: i128,
    supply: u32,
    base_price: i128,
    slope: i128,
    reward_pool: i128,
    total_staked: i128,
}

impl Market {
    fn new(config: Config) -> Self {
        Self {
            reserve: 1_000_000,
            supply: 100,
            base_price: 1_000,
            slope: 3,
            reward_pool: config.reward_pool,
            total_staked: 0,
        }
    }

    fn quote_buy(&self, amount: u32, fee_bps: u32) -> i128 {
        let gross = compute_price(
            self.base_price,
            self.slope,
            self.supply,
            amount,
            CurvePreset::Linear,
        )
        .expect("simulation inputs fit production arithmetic");
        gross + apply_percentage_fee(gross, fee_bps).unwrap()
    }

    fn quote_sell(&self, amount: u32, fee_bps: u32) -> i128 {
        let start = self
            .supply
            .checked_sub(amount)
            .expect("cannot sell more than supply");
        let gross = compute_price(
            self.base_price,
            self.slope,
            start,
            amount,
            CurvePreset::Linear,
        )
        .expect("simulation inputs fit production arithmetic");
        gross - apply_percentage_fee(gross, fee_bps).unwrap()
    }

    fn buy(&mut self, amount: u32, fee_bps: u32) -> i128 {
        let paid = self.quote_buy(amount, fee_bps);
        self.reserve += paid;
        self.supply += amount;
        paid
    }

    fn sell(&mut self, amount: u32, fee_bps: u32) -> i128 {
        let proceeds = self.quote_sell(amount, fee_bps);
        self.supply -= amount;
        self.reserve -= proceeds;
        proceeds
    }

    fn claim_rewards(&mut self, staked: i128, multiplier_bps: u32) -> i128 {
        if self.total_staked == 0 {
            return 0;
        }
        let base = self.reward_pool * staked / self.total_staked;
        let requested = base * i128::from(multiplier_bps) / BPS;
        let paid = requested.min(self.reward_pool).max(0);
        self.reward_pool -= paid;
        self.reserve -= paid;
        paid
    }
}

fn run_strategy(strategy: Strategy, rng: &mut Rng, config: Config) -> SequenceResult {
    let mut market = Market::new(config);
    let before = market.reserve;
    let mut agent = AgentResult::default();
    let amount = rng.range(1, 5) as u32;

    match strategy {
        Strategy::Sandwich => {
            let front_run = market.buy(amount, config.fee_bps);
            agent.risk_taken += front_run;
            let victim_amount = rng.range(1, 8) as u32;
            market.buy(victim_amount, config.fee_bps);
            let back_run = market.sell(amount, config.fee_bps);
            agent.profit += back_run - front_run;
            agent.steps = 3;
        }
        Strategy::WashTrading => {
            for _ in 0..rng.range(2, 5) {
                let paid = market.buy(amount, config.fee_bps);
                let proceeds = market.sell(amount, config.fee_bps);
                agent.risk_taken += paid;
                agent.profit += proceeds - paid;
                agent.steps += 2;
            }
        }
        Strategy::RewardFarming => {
            let paid = market.buy(amount, config.fee_bps);
            market.total_staked = i128::from(amount);
            let reward = market.claim_rewards(i128::from(amount), config.reward_multiplier_bps);
            let proceeds = market.sell(amount, config.fee_bps);
            agent.risk_taken = paid;
            agent.profit = reward + proceeds - paid;
            agent.steps = 3;
        }
        Strategy::GovernanceBuyAndVote => {
            let paid = market.buy(amount, config.fee_bps);
            // Voting grants no transferable value; this models the required
            // economic cost of acquiring voting power.
            let proceeds = market.sell(amount, config.fee_bps);
            agent.risk_taken = paid;
            agent.profit = proceeds - paid;
            agent.steps = 3;
        }
        Strategy::DrainReserve => {
            // The protected path caps a withdrawal at the available reserve.
            // A simulated malicious request must not make the reserve negative.
            let requested = market.reserve + i128::from(rng.range(1, 10_000));
            let paid = requested.min(market.reserve).max(0);
            market.reserve -= paid;
            agent.profit = paid - requested;
            agent.risk_taken = requested;
            agent.steps = 1;
        }
    }

    SequenceResult {
        reserve_before: before,
        reserve_after: market.reserve,
        result: agent,
    }
}

fn simulate(seed: u64, config: Config) -> Report {
    let mut rng = Rng::new(seed);
    let mut results = Vec::new();
    let mut most_profitable = (Strategy::Sandwich, i128::MIN);
    let mut reserve_drain = 0;

    for strategy in Strategy::ALL {
        let mut aggregate = AgentResult::default();
        for _ in 0..config.iterations {
            let sequence = run_strategy(strategy, &mut rng, config);
            assert!(
                sequence.reserve_after >= 0,
                "reserve insolvency in {}",
                strategy.name()
            );
            aggregate.profit += sequence.result.profit;
            aggregate.risk_taken += sequence.result.risk_taken;
            aggregate.steps += sequence.result.steps;
            reserve_drain = reserve_drain.max(sequence.reserve_before - sequence.reserve_after);
        }
        if aggregate.profit > most_profitable.1 {
            most_profitable = (strategy, aggregate.profit);
        }
        results.push((strategy, aggregate));
    }

    Report {
        seed,
        iterations: config.iterations,
        sequence_count: config.iterations * Strategy::ALL.len(),
        most_profitable,
        reserve_drain,
        results,
    }
}

fn print_report(report: &Report) {
    eprintln!(
        "economic simulation seed={} iterations={} sequences={}",
        report.seed, report.iterations, report.sequence_count
    );
    for (strategy, result) in &report.results {
        eprintln!(
            "  {:<24} pnl={:>8} risk={:>10} steps={}",
            strategy.name(),
            result.profit,
            result.risk_taken,
            result.steps
        );
    }
    eprintln!(
        "  most profitable: {} ({})\n  maximum reserve movement: {}",
        report.most_profitable.0.name(),
        report.most_profitable.1,
        report.reserve_drain
    );
}

#[test]
fn seeded_adversaries_are_non_profitable_and_solvent() {
    let iterations = std::env::var("SIMULATION_ITERATIONS")
        .ok()
        .and_then(|value| value.parse().ok())
        .unwrap_or(64);
    let report = simulate(0x1328_2026, Config::safe(iterations));
    print_report(&report);
    assert!(report.most_profitable.1 <= TOLERANCE);
}

#[test]
fn every_strategy_runs_against_current_curve_and_incentive_model() {
    let report = simulate(0x5eed, Config::safe(8));
    assert_eq!(report.sequence_count, 40);
    assert_eq!(report.results.len(), Strategy::ALL.len());
    assert!(report.results.iter().all(|(_, result)| result.steps > 0));
}

#[test]
fn same_seed_replays_identically() {
    let left = simulate(42, Config::safe(32));
    let right = simulate(42, Config::safe(32));
    assert_eq!(left.most_profitable.1, right.most_profitable.1);
    assert_eq!(left.reserve_drain, right.reserve_drain);
    assert_eq!(
        left.results
            .iter()
            .map(|(_, r)| r.profit)
            .collect::<Vec<_>>(),
        right
            .results
            .iter()
            .map(|(_, r)| r.profit)
            .collect::<Vec<_>>()
    );
}

#[test]
fn weakened_reward_multiplier_is_detected() {
    let mut config = Config::safe(1);
    config.reward_pool = 100_000;
    // This deliberately weakened setting represents an incentive bug: rewards
    // are paid twice while the reserve is only funded once.
    config.reward_multiplier_bps = 20_000;
    let result = run_strategy(Strategy::RewardFarming, &mut Rng::new(7), config);
    assert!(
        result.result.profit > TOLERANCE,
        "the deliberately weakened incentive must make reward farming profitable"
    );
}

#[test]
fn weakened_zero_fee_setting_is_detected() {
    let mut config = Config::safe(1);
    config.fee_bps = 0;
    // With a strictly increasing curve, a zero-fee sandwich remains exposed to
    // the victim's price movement. The harness must report that extraction.
    let result = run_strategy(Strategy::Sandwich, &mut Rng::new(9), config);
    assert!(
        result.result.profit > TOLERANCE,
        "zero-fee setting must be visible in the adversary report"
    );
}
