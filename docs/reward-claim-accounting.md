# Reward-claim accounting

Dividend and seasonal reward claims use a composite claim key owned by the
distribution epoch and recipient:

- key-dividend: `Claimed(key_id, dividend_id, wallet)`
- seasonal-rewards: `Claimed(campaign_id, wallet)`

The claim transition is atomic: validate the epoch and recipient allocation,
update the aggregate claimed amount, set the recipient claim marker, then emit
the claim event and perform any token transfer. Soroban rolls back the whole
invocation if an external transfer fails, so a retry sees the same unclaimed
state. Repeated successful calls see the marker and return `AlreadyClaimed`.

The claim paths are also protected by the shared temporary-storage
`ReentrancyGuard`. A seasonal allocation that rounds down to zero returns
`NoRewardClaimable` before writing the marker, so a zero-value attempt cannot
consume the recipient's claim.

Storage keys and public claim method signatures remain unchanged.
