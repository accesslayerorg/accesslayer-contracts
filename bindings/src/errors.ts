// AUTO-GENERATED FILE - DO NOT EDIT.
// Typed error-enum registry. Every `#[contracterror]` enum from every
// generated contract spec is re-exported under its contract name, so callers
// can map a raw `u32` error code to the variant name and message.
// Regenerate with: ./scripts/generate-bindings.sh

import { AccessControlError as accessControl_AccessControlError } from "./contracts/access-control.js";
import { BadgeError as badgeContract_BadgeError } from "./contracts/badge-contract.js";
import { Errors as batchTradeContract_Error } from "./contracts/batch-trade-contract.js";
import { Errors_2 as batchTradeContract_Error_2 } from "./contracts/batch-trade-contract.js";
import { ContractError as bountyBoard_ContractError } from "./contracts/bounty-board.js";
import { Errors as bountyBoard_Error } from "./contracts/bounty-board.js";
import { CircuitBreakerError as circuitBreaker_CircuitBreakerError } from "./contracts/circuit-breaker.js";
import { AllowanceError as creatorKeys_AllowanceError } from "./contracts/creator-keys.js";
import { AttestationError as creatorKeys_AttestationError } from "./contracts/creator-keys.js";
import { BondError as creatorKeys_BondError } from "./contracts/creator-keys.js";
import { BundleError as creatorKeys_BundleError } from "./contracts/creator-keys.js";
import { CircuitBreakerRemoteError as creatorKeys_CircuitBreakerRemoteError } from "./contracts/creator-keys.js";
import { CooldownError as creatorKeys_CooldownError } from "./contracts/creator-keys.js";
import { CurveConfigError as creatorKeys_CurveConfigError } from "./contracts/creator-keys.js";
import { EmergencyPauseError as creatorKeys_EmergencyPauseError } from "./contracts/creator-keys.js";
import { Errors as creatorKeys_Error } from "./contracts/creator-keys.js";
import { EscalationError as creatorKeys_EscalationError } from "./contracts/creator-keys.js";
import { EventError as creatorKeys_EventError } from "./contracts/creator-keys.js";
import { FeatureError as creatorKeys_FeatureError } from "./contracts/creator-keys.js";
import { LpRewardError as creatorKeys_LpRewardError } from "./contracts/creator-keys.js";
import { PollError as creatorKeys_PollError } from "./contracts/creator-keys.js";
import { RatingError as creatorKeys_RatingError } from "./contracts/creator-keys.js";
import { ReputationError as creatorKeys_ReputationError } from "./contracts/creator-keys.js";
import { RescueError as creatorKeys_RescueError } from "./contracts/creator-keys.js";
import { SellTaxError as creatorKeys_SellTaxError } from "./contracts/creator-keys.js";
import { StakingError as creatorKeys_StakingError } from "./contracts/creator-keys.js";
import { SubscriptionTierError as creatorKeys_SubscriptionTierError } from "./contracts/creator-keys.js";
import { SwapError as creatorKeys_SwapError } from "./contracts/creator-keys.js";
import { TradeLimitError as creatorKeys_TradeLimitError } from "./contracts/creator-keys.js";
import { AllowanceError as creatorKeysFactory_AllowanceError } from "./contracts/creator-keys-factory.js";
import { AttestationError as creatorKeysFactory_AttestationError } from "./contracts/creator-keys-factory.js";
import { BondError as creatorKeysFactory_BondError } from "./contracts/creator-keys-factory.js";
import { BundleError as creatorKeysFactory_BundleError } from "./contracts/creator-keys-factory.js";
import { CircuitBreakerRemoteError as creatorKeysFactory_CircuitBreakerRemoteError } from "./contracts/creator-keys-factory.js";
import { CooldownError as creatorKeysFactory_CooldownError } from "./contracts/creator-keys-factory.js";
import { CurveConfigError as creatorKeysFactory_CurveConfigError } from "./contracts/creator-keys-factory.js";
import { EmergencyPauseError as creatorKeysFactory_EmergencyPauseError } from "./contracts/creator-keys-factory.js";
import { Errors as creatorKeysFactory_Error } from "./contracts/creator-keys-factory.js";
import { EscalationError as creatorKeysFactory_EscalationError } from "./contracts/creator-keys-factory.js";
import { EventError as creatorKeysFactory_EventError } from "./contracts/creator-keys-factory.js";
import { FactoryError as creatorKeysFactory_FactoryError } from "./contracts/creator-keys-factory.js";
import { FeatureError as creatorKeysFactory_FeatureError } from "./contracts/creator-keys-factory.js";
import { LpRewardError as creatorKeysFactory_LpRewardError } from "./contracts/creator-keys-factory.js";
import { PollError as creatorKeysFactory_PollError } from "./contracts/creator-keys-factory.js";
import { RatingError as creatorKeysFactory_RatingError } from "./contracts/creator-keys-factory.js";
import { ReputationError as creatorKeysFactory_ReputationError } from "./contracts/creator-keys-factory.js";
import { RescueError as creatorKeysFactory_RescueError } from "./contracts/creator-keys-factory.js";
import { SellTaxError as creatorKeysFactory_SellTaxError } from "./contracts/creator-keys-factory.js";
import { StakingError as creatorKeysFactory_StakingError } from "./contracts/creator-keys-factory.js";
import { SubscriptionTierError as creatorKeysFactory_SubscriptionTierError } from "./contracts/creator-keys-factory.js";
import { SwapError as creatorKeysFactory_SwapError } from "./contracts/creator-keys-factory.js";
import { TradeLimitError as creatorKeysFactory_TradeLimitError } from "./contracts/creator-keys-factory.js";
import { Errors as creatorPenalty_Error } from "./contracts/creator-penalty.js";
import { DividendError as dividendContract_DividendError } from "./contracts/dividend-contract.js";
import { Errors as dividendContract_Error } from "./contracts/dividend-contract.js";
import { Errors as feeDiscountContract_Error } from "./contracts/fee-discount-contract.js";
import { Errors_2 as feeDiscountContract_Error_2 } from "./contracts/fee-discount-contract.js";
import { Errors as holderInsurancePool_Error } from "./contracts/holder-insurance-pool.js";
import { Errors_2 as holderInsurancePool_Error_2 } from "./contracts/holder-insurance-pool.js";
import { ContractError as holderMilestones_ContractError } from "./contracts/holder-milestones.js";
import { Errors as holderMilestones_Error } from "./contracts/holder-milestones.js";
import { ContractError as holderRewards_ContractError } from "./contracts/holder-rewards.js";
import { Errors as holderRewards_Error } from "./contracts/holder-rewards.js";
import { Errors as keeperRegistry_Error } from "./contracts/keeper-registry.js";
import { KeeperRegistryError as keeperRegistry_KeeperRegistryError } from "./contracts/keeper-registry.js";
import { AnalyticsSnapshotError as keyAnalytics_AnalyticsSnapshotError } from "./contracts/key-analytics.js";
import { Errors as keyAnalytics_Error } from "./contracts/key-analytics.js";
import { DiscoveryError as keyDiscoveryRegistry_DiscoveryError } from "./contracts/key-discovery-registry.js";
import { Errors as keyDividendContract_Error } from "./contracts/key-dividend-contract.js";
import { KeyDividendError as keyDividendContract_KeyDividendError } from "./contracts/key-dividend-contract.js";
import { Errors as keyFeeDiscountContract_Error } from "./contracts/key-fee-discount-contract.js";
import { Errors_2 as keyFeeDiscountContract_Error_2 } from "./contracts/key-fee-discount-contract.js";
import { HealthScoreError as keyHealthScore_HealthScoreError } from "./contracts/key-health-score.js";
import { ContractError as keyInsurance_ContractError } from "./contracts/key-insurance.js";
import { LiquidityDepthError as keyLiquidityDepth_LiquidityDepthError } from "./contracts/key-liquidity-depth.js";
import { ContractError as keyReputation_ContractError } from "./contracts/key-reputation.js";
import { ContractError as keySpotlight_ContractError } from "./contracts/key-spotlight.js";
import { Errors as keySpotlight_Error } from "./contracts/key-spotlight.js";
import { Errors as keyStakingContract_Error } from "./contracts/key-staking-contract.js";
import { KeyStakingError as keyStakingContract_KeyStakingError } from "./contracts/key-staking-contract.js";
import { AuctionError as launchAuction_AuctionError } from "./contracts/launch-auction.js";
import { Errors as launchAuction_Error } from "./contracts/launch-auction.js";
import { Errors as leaderboardContract_Error } from "./contracts/leaderboard-contract.js";
import { Errors as lpRewardContract_Error } from "./contracts/lp-reward-contract.js";
import { LpRewardError as lpRewardContract_LpRewardError } from "./contracts/lp-reward-contract.js";
import { Errors as multisigAdmin_Error } from "./contracts/multisig-admin.js";
import { MultisigError as multisigAdmin_MultisigError } from "./contracts/multisig-admin.js";
import { Errors as nonceRegistry_Error } from "./contracts/nonce-registry.js";
import { NonceRegistryError as nonceRegistry_NonceRegistryError } from "./contracts/nonce-registry.js";
import { Errors as personhoodHook_Error } from "./contracts/personhood-hook.js";
import { PersonhoodError as personhoodHook_PersonhoodError } from "./contracts/personhood-hook.js";
import { Errors as presaleReservations_Error } from "./contracts/presale-reservations.js";
import { ReservationError as presaleReservations_ReservationError } from "./contracts/presale-reservations.js";
import { Errors as protocolConfigSnapshot_Error } from "./contracts/protocol-config-snapshot.js";
import { SnapshotError as protocolConfigSnapshot_SnapshotError } from "./contracts/protocol-config-snapshot.js";
import { Errors as protocolFeeContract_Error } from "./contracts/protocol-fee-contract.js";
import { FeeError as protocolFeeContract_FeeError } from "./contracts/protocol-fee-contract.js";
import { RatingError as ratingContract_RatingError } from "./contracts/rating-contract.js";
import { ContractError as referralContract_ContractError } from "./contracts/referral-contract.js";
import { ReserveError as reserveContract_ReserveError } from "./contracts/reserve-contract.js";
import { Errors as safeModeContract_Error } from "./contracts/safe-mode-contract.js";
import { Errors_2 as safeModeContract_Error_2 } from "./contracts/safe-mode-contract.js";
import { Errors as sealedLaunchAuction_Error } from "./contracts/sealed-launch-auction.js";
import { Errors_2 as sealedLaunchAuction_Error_2 } from "./contracts/sealed-launch-auction.js";
import { Errors as sessionNonce_Error } from "./contracts/session-nonce.js";
import { SessionNonceError as sessionNonce_SessionNonceError } from "./contracts/session-nonce.js";
import { Errors as signedQuoteExecution_Error } from "./contracts/signed-quote-execution.js";
import { QuoteError as signedQuoteExecution_QuoteError } from "./contracts/signed-quote-execution.js";
import { Errors as socialMetadataContract_Error } from "./contracts/social-metadata-contract.js";
import { Errors_2 as socialMetadataContract_Error_2 } from "./contracts/social-metadata-contract.js";
import { Errors as sponsoredTransactions_Error } from "./contracts/sponsored-transactions.js";
import { Errors_2 as sponsoredTransactions_Error_2 } from "./contracts/sponsored-transactions.js";
import { CleanupError as storageCleanup_CleanupError } from "./contracts/storage-cleanup.js";
import { Errors as storageCleanup_Error } from "./contracts/storage-cleanup.js";
import { ContractError as subscriptionContract_ContractError } from "./contracts/subscription-contract.js";
import { Errors as subscriptionContract_Error } from "./contracts/subscription-contract.js";
import { Errors as timelock_Error } from "./contracts/timelock.js";
import { TimelockError as timelock_TimelockError } from "./contracts/timelock.js";
import { Errors as treasuryContract_Error } from "./contracts/treasury-contract.js";
import { TreasuryError as treasuryContract_TreasuryError } from "./contracts/treasury-contract.js";
import { DiversificationError as treasuryDiversification_DiversificationError } from "./contracts/treasury-diversification.js";
import { Errors as treasuryDiversification_Error } from "./contracts/treasury-diversification.js";
import { Errors as twapOracleContract_Error } from "./contracts/twap-oracle-contract.js";
import { TwapOracleError as twapOracleContract_TwapOracleError } from "./contracts/twap-oracle-contract.js";
import { ContractError as vestingContract_ContractError } from "./contracts/vesting-contract.js";
import { Errors as vestingContract_Error } from "./contracts/vesting-contract.js";
import { Errors as voteEscrowContract_Error } from "./contracts/vote-escrow-contract.js";
import { Errors_2 as voteEscrowContract_Error_2 } from "./contracts/vote-escrow-contract.js";

export const contractErrorEnums = {
  "access-control": {
    "AccessControlError": accessControl_AccessControlError,
  },
  "badge-contract": {
    "BadgeError": badgeContract_BadgeError,
  },
  "batch-trade-contract": {
    "Error": batchTradeContract_Error,
    "Error_2": batchTradeContract_Error_2,
  },
  "bounty-board": {
    "ContractError": bountyBoard_ContractError,
    "Error": bountyBoard_Error,
  },
  "circuit-breaker": {
    "CircuitBreakerError": circuitBreaker_CircuitBreakerError,
  },
  "creator-keys": {
    "AllowanceError": creatorKeys_AllowanceError,
    "AttestationError": creatorKeys_AttestationError,
    "BondError": creatorKeys_BondError,
    "BundleError": creatorKeys_BundleError,
    "CircuitBreakerRemoteError": creatorKeys_CircuitBreakerRemoteError,
    "CooldownError": creatorKeys_CooldownError,
    "CurveConfigError": creatorKeys_CurveConfigError,
    "EmergencyPauseError": creatorKeys_EmergencyPauseError,
    "Error": creatorKeys_Error,
    "EscalationError": creatorKeys_EscalationError,
    "EventError": creatorKeys_EventError,
    "FeatureError": creatorKeys_FeatureError,
    "LpRewardError": creatorKeys_LpRewardError,
    "PollError": creatorKeys_PollError,
    "RatingError": creatorKeys_RatingError,
    "ReputationError": creatorKeys_ReputationError,
    "RescueError": creatorKeys_RescueError,
    "SellTaxError": creatorKeys_SellTaxError,
    "StakingError": creatorKeys_StakingError,
    "SubscriptionTierError": creatorKeys_SubscriptionTierError,
    "SwapError": creatorKeys_SwapError,
    "TradeLimitError": creatorKeys_TradeLimitError,
  },
  "creator-keys-factory": {
    "AllowanceError": creatorKeysFactory_AllowanceError,
    "AttestationError": creatorKeysFactory_AttestationError,
    "BondError": creatorKeysFactory_BondError,
    "BundleError": creatorKeysFactory_BundleError,
    "CircuitBreakerRemoteError": creatorKeysFactory_CircuitBreakerRemoteError,
    "CooldownError": creatorKeysFactory_CooldownError,
    "CurveConfigError": creatorKeysFactory_CurveConfigError,
    "EmergencyPauseError": creatorKeysFactory_EmergencyPauseError,
    "Error": creatorKeysFactory_Error,
    "EscalationError": creatorKeysFactory_EscalationError,
    "EventError": creatorKeysFactory_EventError,
    "FactoryError": creatorKeysFactory_FactoryError,
    "FeatureError": creatorKeysFactory_FeatureError,
    "LpRewardError": creatorKeysFactory_LpRewardError,
    "PollError": creatorKeysFactory_PollError,
    "RatingError": creatorKeysFactory_RatingError,
    "ReputationError": creatorKeysFactory_ReputationError,
    "RescueError": creatorKeysFactory_RescueError,
    "SellTaxError": creatorKeysFactory_SellTaxError,
    "StakingError": creatorKeysFactory_StakingError,
    "SubscriptionTierError": creatorKeysFactory_SubscriptionTierError,
    "SwapError": creatorKeysFactory_SwapError,
    "TradeLimitError": creatorKeysFactory_TradeLimitError,
  },
  "creator-penalty": {
    "Error": creatorPenalty_Error,
  },
  "dividend-contract": {
    "DividendError": dividendContract_DividendError,
    "Error": dividendContract_Error,
  },
  "fee-discount-contract": {
    "Error": feeDiscountContract_Error,
    "Error_2": feeDiscountContract_Error_2,
  },
  "holder-insurance-pool": {
    "Error": holderInsurancePool_Error,
    "Error_2": holderInsurancePool_Error_2,
  },
  "holder-milestones": {
    "ContractError": holderMilestones_ContractError,
    "Error": holderMilestones_Error,
  },
  "holder-rewards": {
    "ContractError": holderRewards_ContractError,
    "Error": holderRewards_Error,
  },
  "keeper-registry": {
    "Error": keeperRegistry_Error,
    "KeeperRegistryError": keeperRegistry_KeeperRegistryError,
  },
  "key-analytics": {
    "AnalyticsSnapshotError": keyAnalytics_AnalyticsSnapshotError,
    "Error": keyAnalytics_Error,
  },
  "key-discovery-registry": {
    "DiscoveryError": keyDiscoveryRegistry_DiscoveryError,
  },
  "key-dividend-contract": {
    "Error": keyDividendContract_Error,
    "KeyDividendError": keyDividendContract_KeyDividendError,
  },
  "key-fee-discount-contract": {
    "Error": keyFeeDiscountContract_Error,
    "Error_2": keyFeeDiscountContract_Error_2,
  },
  "key-health-score": {
    "HealthScoreError": keyHealthScore_HealthScoreError,
  },
  "key-insurance": {
    "ContractError": keyInsurance_ContractError,
  },
  "key-liquidity-depth": {
    "LiquidityDepthError": keyLiquidityDepth_LiquidityDepthError,
  },
  "key-reputation": {
    "ContractError": keyReputation_ContractError,
  },
  "key-spotlight": {
    "ContractError": keySpotlight_ContractError,
    "Error": keySpotlight_Error,
  },
  "key-staking-contract": {
    "Error": keyStakingContract_Error,
    "KeyStakingError": keyStakingContract_KeyStakingError,
  },
  "launch-auction": {
    "AuctionError": launchAuction_AuctionError,
    "Error": launchAuction_Error,
  },
  "leaderboard-contract": {
    "Error": leaderboardContract_Error,
  },
  "lp-reward-contract": {
    "Error": lpRewardContract_Error,
    "LpRewardError": lpRewardContract_LpRewardError,
  },
  "multisig-admin": {
    "Error": multisigAdmin_Error,
    "MultisigError": multisigAdmin_MultisigError,
  },
  "nonce-registry": {
    "Error": nonceRegistry_Error,
    "NonceRegistryError": nonceRegistry_NonceRegistryError,
  },
  "personhood-hook": {
    "Error": personhoodHook_Error,
    "PersonhoodError": personhoodHook_PersonhoodError,
  },
  "presale-reservations": {
    "Error": presaleReservations_Error,
    "ReservationError": presaleReservations_ReservationError,
  },
  "protocol-config-snapshot": {
    "Error": protocolConfigSnapshot_Error,
    "SnapshotError": protocolConfigSnapshot_SnapshotError,
  },
  "protocol-fee-contract": {
    "Error": protocolFeeContract_Error,
    "FeeError": protocolFeeContract_FeeError,
  },
  "rating-contract": {
    "RatingError": ratingContract_RatingError,
  },
  "referral-contract": {
    "ContractError": referralContract_ContractError,
  },
  "reserve-contract": {
    "ReserveError": reserveContract_ReserveError,
  },
  "safe-mode-contract": {
    "Error": safeModeContract_Error,
    "Error_2": safeModeContract_Error_2,
  },
  "sealed-launch-auction": {
    "Error": sealedLaunchAuction_Error,
    "Error_2": sealedLaunchAuction_Error_2,
  },
  "session-nonce": {
    "Error": sessionNonce_Error,
    "SessionNonceError": sessionNonce_SessionNonceError,
  },
  "signed-quote-execution": {
    "Error": signedQuoteExecution_Error,
    "QuoteError": signedQuoteExecution_QuoteError,
  },
  "social-metadata-contract": {
    "Error": socialMetadataContract_Error,
    "Error_2": socialMetadataContract_Error_2,
  },
  "sponsored-transactions": {
    "Error": sponsoredTransactions_Error,
    "Error_2": sponsoredTransactions_Error_2,
  },
  "storage-cleanup": {
    "CleanupError": storageCleanup_CleanupError,
    "Error": storageCleanup_Error,
  },
  "subscription-contract": {
    "ContractError": subscriptionContract_ContractError,
    "Error": subscriptionContract_Error,
  },
  "timelock": {
    "Error": timelock_Error,
    "TimelockError": timelock_TimelockError,
  },
  "treasury-contract": {
    "Error": treasuryContract_Error,
    "TreasuryError": treasuryContract_TreasuryError,
  },
  "treasury-diversification": {
    "DiversificationError": treasuryDiversification_DiversificationError,
    "Error": treasuryDiversification_Error,
  },
  "twap-oracle-contract": {
    "Error": twapOracleContract_Error,
    "TwapOracleError": twapOracleContract_TwapOracleError,
  },
  "vesting-contract": {
    "ContractError": vestingContract_ContractError,
    "Error": vestingContract_Error,
  },
  "vote-escrow-contract": {
    "Error": voteEscrowContract_Error,
    "Error_2": voteEscrowContract_Error_2,
  },
} as const;

export type ContractName = keyof typeof contractErrorEnums;

/**
 * Resolves a raw contract error code (the `u32` inside a failed `Result`) to
 * the typed enum variant exported by that contract's client.
 */
export function describeContractError(
  contract: ContractName,
  enumName: string,
  code: number,
): { name: string; message: string } | undefined {
  const enums = contractErrorEnums[contract] as Record<string, Record<number, { message: string }>>;
  const errorEnum = enums[enumName];
  if (errorEnum === undefined) return undefined;
  const variant = errorEnum[code];
  if (variant === undefined) return undefined;
  return { name: enumName, message: variant.message };
}
