#![cfg_attr(
    not(test),
    deny(clippy::unwrap_used, clippy::expect_used, clippy::panic)
)]
//! Presale reservations with refundable deposits and priority launch
//! allocation (#1290).
//!
//! Buyers lock a deposit before a launch. They may cancel before the
//! reservation deadline, convert during the priority window with the deposit
//! credited against the purchase, or reclaim the deposit once that window
//! closes. Public purchases only open after the priority window.

#![no_std]
// Soroban's `contractimpl` generates client/args helpers that inherit the
// argument count of configuration entrypoints.
#![allow(clippy::too_many_arguments)]

use soroban_sdk::{
    contract, contracterror, contractimpl, contracttype, token, Address, Env, Symbol,
};

#[cfg(test)]
mod test;

pub const RESERVED_EVENT: &str = "reserved";
pub const RESERVATION_CANCELLED_EVENT: &str = "reservation_cancelled";
pub const RESERVATION_CONVERTED_EVENT: &str = "reservation_converted";
pub const RESERVATION_REFUNDED_EVENT: &str = "reservation_refunded";
pub const INITIALIZED_EVENT: &str = "initialized";
pub const RESERVATIONS_OPENED_EVENT: &str = "reservations_opened";
pub const LAUNCH_CONFIGURED_EVENT: &str = "launch_configured";
pub const KEYS_FUNDED_EVENT: &str = "keys_funded";
pub const PUBLIC_PURCHASE_EVENT: &str = "public_purchase";
pub const PROCEEDS_WITHDRAWN_EVENT: &str = "proceeds_withdrawn";


#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq, PartialOrd, Ord)]
#[repr(u32)]
pub enum ReservationError {
    AlreadyInitialized = 1,
    NotInitialized = 2,
    Unauthorized = 3,
    AlreadyOpen = 4,
    SaleNotFound = 5,
    InvalidConfiguration = 6,
    InvalidAmount = 7,
    ReservationClosed = 8,
    ReservationExists = 9,
    NoReservation = 10,
    CapacityExceeded = 11,
    WalletCapExceeded = 12,
    LaunchNotConfigured = 13,
    ConversionNotOpen = 14,
    ConversionWindowClosed = 15,
    InsufficientKeys = 16,
    ArithmeticOverflow = 17,
    UnsupportedToken = 18,
}

pub use common::keys::presale_reservations::DataKey;

#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct SaleConfig {
    pub creator: Address,
    pub key_id: Address,
    pub max_reservations: u32,
    pub deposit_per_key: i128,
    pub end_ledger: u32,
    pub total_reserved: u32,
    pub available_keys: i128,
    pub proceeds: i128,
    /// Total payment-token units currently owed to buyers as refundable deposits.
    /// This sum must always remain intact in the contract's payment-token balance.
    /// `withdraw_proceeds` is guarded so it cannot touch these funds.
    pub outstanding_deposits: i128,
    pub launch_configured: bool,
    pub launch_price: i128,
    pub max_per_wallet: u32,
    pub public_open_ledger: u32,
    pub cancellation_fee_bps: u32,
    pub protocol_fee_bps: u32,
    pub royalty_bps: u32,
}

#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct Reservation {
    pub quantity: u32,
    pub deposit: i128,
}

#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct ReservationEvent {
    pub quantity: u32,
    pub amount: i128,
}

#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct InitializedEvent {
    pub payment_token: Address,
    pub key_token: Address,
    pub treasury: Address,
    pub royalty_recipient: Address,
}

#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct ReservationsOpenedEvent {
    pub max_reservations: u32,
    pub deposit_per_key: i128,
    pub end_ledger: u32,
}

#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct LaunchConfiguredEvent {
    pub launch_price: i128,
    pub max_per_wallet: u32,
    pub public_open_ledger: u32,
    pub cancellation_fee_bps: u32,
    pub protocol_fee_bps: u32,
    pub royalty_bps: u32,
}

#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct KeysFundedEvent {
    pub amount: i128,
    /// Escrowed key balance after funding.
    pub available_keys: i128,
}

#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct ProceedsWithdrawnEvent {
    pub amount: i128,
}

#[contract]
pub struct PresaleReservationsContract;

#[contractimpl]
impl PresaleReservationsContract {
    /// Initializes the contract with its admin, the payment and key tokens, and the treasury and
    /// royalty recipients.
    ///
    /// # Authorization
    ///
    /// `admin` must authorize the call.
    ///
    /// # Errors
    ///
    /// - `ReservationError::AlreadyInitialized`
    pub fn initialize(
        env: Env,
        admin: Address,
        payment_token: Address,
        key_token: Address,
        treasury: Address,
        royalty_recipient: Address,
    ) -> Result<(), ReservationError> {
        if env.storage().instance().has(&DataKey::Admin) {
            return Err(ReservationError::AlreadyInitialized);
        }
        admin.require_auth();
        let instance = env.storage().instance();
        instance.set(&DataKey::Admin, &admin);
        instance.set(&DataKey::PaymentToken, &payment_token);
        instance.set(&DataKey::KeyToken, &key_token);
        instance.set(&DataKey::Treasury, &treasury);
        instance.set(&DataKey::RoyaltyRecipient, &royalty_recipient);
        env.events().publish(
            (Symbol::new(&env, INITIALIZED_EVENT), admin),
            InitializedEvent {
                payment_token,
                key_token,
                treasury,
                royalty_recipient,
            },
        );
        Ok(())
    }

    /// Opens the reservation book for `key_id`. The launch parameters are
    /// configured separately with [`Self::configure_launch`].
    ///
    /// # Authorization
    ///
    /// `creator` must authorize the call.
    ///
    /// # Errors
    ///
    /// - `ReservationError::InvalidConfiguration`
    /// - `ReservationError::AlreadyOpen`
    /// - `ReservationError::NotInitialized`
    pub fn open_reservations(
        env: Env,
        creator: Address,
        key_id: Address,
        max_reservations: u32,
        deposit_per_key: i128,
        end_ledger: u32,
    ) -> Result<(), ReservationError> {
        Self::require_initialized(&env)?;
        creator.require_auth();
        if max_reservations == 0 || deposit_per_key <= 0 || end_ledger <= env.ledger().sequence() {
            return Err(ReservationError::InvalidConfiguration);
        }
        let key = DataKey::Sale(key_id.clone());
        if env.storage().persistent().has(&key) {
            return Err(ReservationError::AlreadyOpen);
        }
        let sale_creator = creator;
        env.storage().persistent().set(
            &key,
            &SaleConfig {
                creator: sale_creator.clone(),
                key_id: key_id.clone(),
                max_reservations,
                deposit_per_key,
                end_ledger,
                total_reserved: 0,
                available_keys: 0,
                proceeds: 0,
                outstanding_deposits: 0,
                launch_configured: false,
                launch_price: 0,
                max_per_wallet: max_reservations,
                public_open_ledger: end_ledger,
                cancellation_fee_bps: 0,
                protocol_fee_bps: 0,
                royalty_bps: 0,
            },
        );
        env.events().publish(
            (
                Symbol::new(&env, RESERVATIONS_OPENED_EVENT),
                sale_creator,
                key_id,
            ),
            ReservationsOpenedEvent {
                max_reservations,
                deposit_per_key,
                end_ledger,
            },
        );
        Ok(())
    }

    /// Sets launch pricing, the priority window and fee configuration.
    ///
    /// # Authorization
    ///
    /// `creator` must authorize the call.
    ///
    /// # Errors
    ///
    /// - `ReservationError::SaleNotFound`
    /// - `ReservationError::Unauthorized`
    /// - `ReservationError::InvalidConfiguration`
    /// - `ReservationError::NotInitialized`
    pub fn configure_launch(
        env: Env,
        creator: Address,
        key_id: Address,
        launch_price: i128,
        max_per_wallet: u32,
        public_open_ledger: u32,
        cancellation_fee_bps: u32,
        protocol_fee_bps: u32,
        royalty_bps: u32,
    ) -> Result<(), ReservationError> {
        Self::require_initialized(&env)?;
        let key = DataKey::Sale(key_id.clone());
        let mut sale: SaleConfig = env
            .storage()
            .persistent()
            .get(&key)
            .ok_or(ReservationError::SaleNotFound)?;
        if creator != sale.creator {
            return Err(ReservationError::Unauthorized);
        }
        creator.require_auth();
        if launch_price <= 0
            || max_per_wallet == 0
            || public_open_ledger <= sale.end_ledger
            || cancellation_fee_bps > common::bps::BPS_DENOMINATOR
            || protocol_fee_bps > common::bps::BPS_DENOMINATOR
            || royalty_bps > common::bps::BPS_DENOMINATOR
        {
            return Err(ReservationError::InvalidConfiguration);
        }
        sale.launch_configured = true;
        sale.launch_price = launch_price;
        sale.max_per_wallet = max_per_wallet;
        sale.public_open_ledger = public_open_ledger;
        sale.cancellation_fee_bps = cancellation_fee_bps;
        sale.protocol_fee_bps = protocol_fee_bps;
        sale.royalty_bps = royalty_bps;
        env.storage().persistent().set(&key, &sale);
        env.events().publish(
            (Symbol::new(&env, LAUNCH_CONFIGURED_EVENT), creator, key_id),
            LaunchConfiguredEvent {
                launch_price,
                max_per_wallet,
                public_open_ledger,
                cancellation_fee_bps,
                protocol_fee_bps,
                royalty_bps,
            },
        );
        Ok(())
    }

    /// Escrows keys that will be delivered on conversion or public purchase.
    ///
    /// # Authorization
    ///
    /// `creator` must authorize the call.
    ///
    /// # Errors
    ///
    /// - `ReservationError::SaleNotFound`
    /// - `ReservationError::Unauthorized`
    /// - `ReservationError::InvalidAmount`
    /// - `ReservationError::ArithmeticOverflow`
    /// - `ReservationError::NotInitialized`
    /// - `ReservationError::UnsupportedToken`
    pub fn fund_keys(
        env: Env,
        creator: Address,
        key_id: Address,
        amount: i128,
    ) -> Result<(), ReservationError> {
        Self::require_initialized(&env)?;
        let key = DataKey::Sale(key_id.clone());
        let mut sale: SaleConfig = env
            .storage()
            .persistent()
            .get(&key)
            .ok_or(ReservationError::SaleNotFound)?;
        if creator != sale.creator {
            return Err(ReservationError::Unauthorized);
        }
        creator.require_auth();
        if amount <= 0 {
            return Err(ReservationError::InvalidAmount);
        }
        let key_token: Address = env
            .storage()
            .instance()
            .get(&DataKey::KeyToken)
            .ok_or(ReservationError::NotInitialized)?;
        common::transfer_exact(
            &env,
            &key_token,
            &creator,
            &env.current_contract_address(),
            amount,
        )
        .map_err(|_| ReservationError::UnsupportedToken)?;
        sale.available_keys = sale
            .available_keys
            .checked_add(amount)
            .ok_or(ReservationError::ArithmeticOverflow)?;
        let available_keys = sale.available_keys;
        env.storage().persistent().set(&key, &sale);
        env.events().publish(
            (Symbol::new(&env, KEYS_FUNDED_EVENT), creator, key_id),
            KeysFundedEvent {
                amount,
                available_keys,
            },
        );
        Ok(())
    }

    /// Locks `quantity * deposit_per_key` for `buyer`.
    ///
    /// # Authorization
    ///
    /// `buyer` must authorize the call.
    ///
    /// # Errors
    ///
    /// - `ReservationError::InvalidAmount`
    /// - `ReservationError::SaleNotFound`
    /// - `ReservationError::ReservationClosed`
    /// - `ReservationError::ReservationExists`
    /// - `ReservationError::WalletCapExceeded`
    /// - `ReservationError::ArithmeticOverflow`
    /// - `ReservationError::CapacityExceeded`
    /// - `ReservationError::NotInitialized`
    /// - `ReservationError::UnsupportedToken`
    pub fn reserve(
        env: Env,
        buyer: Address,
        key_id: Address,
        quantity: u32,
    ) -> Result<i128, ReservationError> {
        Self::require_initialized(&env)?;
        buyer.require_auth();
        if quantity == 0 {
            return Err(ReservationError::InvalidAmount);
        }
        let key = DataKey::Sale(key_id.clone());
        let mut sale: SaleConfig = env
            .storage()
            .persistent()
            .get(&key)
            .ok_or(ReservationError::SaleNotFound)?;
        if env.ledger().sequence() >= sale.end_ledger {
            return Err(ReservationError::ReservationClosed);
        }
        let reservation_key = DataKey::Reservation(buyer.clone(), key_id.clone());
        if env.storage().persistent().has(&reservation_key) {
            return Err(ReservationError::ReservationExists);
        }
        if quantity > sale.max_per_wallet {
            return Err(ReservationError::WalletCapExceeded);
        }
        sale.total_reserved = sale
            .total_reserved
            .checked_add(quantity)
            .ok_or(ReservationError::ArithmeticOverflow)?;
        if sale.total_reserved > sale.max_reservations {
            return Err(ReservationError::CapacityExceeded);
        }

        let deposit = (quantity as i128)
            .checked_mul(sale.deposit_per_key)
            .ok_or(ReservationError::ArithmeticOverflow)?;
        let payment_token: Address = env
            .storage()
            .instance()
            .get(&DataKey::PaymentToken)
            .ok_or(ReservationError::NotInitialized)?;
        common::transfer_exact(
            &env,
            &payment_token,
            &buyer,
            &env.current_contract_address(),
            deposit,
        )
        .map_err(|_| ReservationError::UnsupportedToken)?;
        env.storage()
            .persistent()
            .set(&reservation_key, &Reservation { quantity, deposit });
        // Track the outstanding deposit liability so withdraw_proceeds cannot
        // touch funds that are owed back to buyers.
        sale.outstanding_deposits = sale
            .outstanding_deposits
            .checked_add(deposit)
            .ok_or(ReservationError::ArithmeticOverflow)?;
        env.storage().persistent().set(&key, &sale);

        env.events().publish(
            (Symbol::new(&env, RESERVED_EVENT), buyer, key_id),
            ReservationEvent {
                quantity,
                amount: deposit,
            },
        );
        Ok(deposit)
    }

    /// Refunds the deposit minus the configured fee before the deadline.
    ///
    /// # Authorization
    ///
    /// `buyer` must authorize the call.
    ///
    /// # Errors
    ///
    /// - `ReservationError::SaleNotFound`
    /// - `ReservationError::ReservationClosed`
    /// - `ReservationError::NoReservation`
    /// - `ReservationError::ArithmeticOverflow`
    /// - `ReservationError::NotInitialized`
    /// - `ReservationError::UnsupportedToken`
    pub fn cancel_reservation(
        env: Env,
        buyer: Address,
        key_id: Address,
    ) -> Result<i128, ReservationError> {
        Self::require_initialized(&env)?;
        buyer.require_auth();
        let key = DataKey::Sale(key_id.clone());
        let mut sale: SaleConfig = env
            .storage()
            .persistent()
            .get(&key)
            .ok_or(ReservationError::SaleNotFound)?;
        if env.ledger().sequence() >= sale.end_ledger {
            return Err(ReservationError::ReservationClosed);
        }
        let reservation_key = DataKey::Reservation(buyer.clone(), key_id.clone());
        let reservation: Reservation = env
            .storage()
            .persistent()
            .get(&reservation_key)
            .ok_or(ReservationError::NoReservation)?;
        let fee = reservation
            .deposit
            .checked_mul(sale.cancellation_fee_bps as i128)
            .and_then(|v| v.checked_div(common::bps::BPS_DENOMINATOR_I128))
            .ok_or(ReservationError::ArithmeticOverflow)?;
        let refund = reservation
            .deposit
            .checked_sub(fee)
            .ok_or(ReservationError::ArithmeticOverflow)?;

        env.storage().persistent().remove(&reservation_key);
        sale.total_reserved -= reservation.quantity;
        // The deposit exits the contract (refund + fee). Reduce the liability.
        sale.outstanding_deposits = sale
            .outstanding_deposits
            .saturating_sub(reservation.deposit);
        env.storage().persistent().set(&key, &sale);

        let payment_token: Address = env
            .storage()
            .instance()
            .get(&DataKey::PaymentToken)
            .ok_or(ReservationError::NotInitialized)?;
        let contract = env.current_contract_address();
        common::transfer_exact(&env, &payment_token, &contract, &buyer, refund)
            .map_err(|_| ReservationError::UnsupportedToken)?;
        if fee > 0 {
            let treasury: Address = env
                .storage()
                .instance()
                .get(&DataKey::Treasury)
                .ok_or(ReservationError::NotInitialized)?;
            common::transfer_exact(&env, &payment_token, &contract, &treasury, fee)
                .map_err(|_| ReservationError::UnsupportedToken)?;
        }

        env.events().publish(
            (
                Symbol::new(&env, RESERVATION_CANCELLED_EVENT),
                buyer,
                key_id,
            ),
            ReservationEvent {
                quantity: reservation.quantity,
                amount: refund,
            },
        );
        Ok(refund)
    }

    /// Converts a reservation during the priority window, crediting the
    /// deposit against the launch cost and fees.
    ///
    /// # Authorization
    ///
    /// `buyer` must authorize the call.
    ///
    /// # Errors
    ///
    /// - `ReservationError::SaleNotFound`
    /// - `ReservationError::LaunchNotConfigured`
    /// - `ReservationError::ConversionNotOpen`
    /// - `ReservationError::ConversionWindowClosed`
    /// - `ReservationError::NoReservation`
    /// - `ReservationError::InsufficientKeys`
    /// - `ReservationError::ArithmeticOverflow`
    /// - `ReservationError::NotInitialized`
    /// - `ReservationError::UnsupportedToken`
    pub fn convert(env: Env, buyer: Address, key_id: Address) -> Result<i128, ReservationError> {
        Self::require_initialized(&env)?;
        buyer.require_auth();
        let key = DataKey::Sale(key_id.clone());
        let mut sale: SaleConfig = env
            .storage()
            .persistent()
            .get(&key)
            .ok_or(ReservationError::SaleNotFound)?;
        if !sale.launch_configured {
            return Err(ReservationError::LaunchNotConfigured);
        }
        if env.ledger().sequence() < sale.end_ledger {
            return Err(ReservationError::ConversionNotOpen);
        }
        if env.ledger().sequence() >= sale.public_open_ledger {
            return Err(ReservationError::ConversionWindowClosed);
        }
        let reservation_key = DataKey::Reservation(buyer.clone(), key_id.clone());
        let reservation: Reservation = env
            .storage()
            .persistent()
            .get(&reservation_key)
            .ok_or(ReservationError::NoReservation)?;
        if sale.available_keys < reservation.quantity as i128 {
            return Err(ReservationError::InsufficientKeys);
        }

        let subtotal = (reservation.quantity as i128)
            .checked_mul(sale.launch_price)
            .ok_or(ReservationError::ArithmeticOverflow)?;
        let protocol_fee = Self::fee(subtotal, sale.protocol_fee_bps)?;
        let royalty_fee = Self::fee(subtotal, sale.royalty_bps)?;
        let gross = subtotal
            .checked_add(protocol_fee)
            .and_then(|v| v.checked_add(royalty_fee))
            .ok_or(ReservationError::ArithmeticOverflow)?;
        let credit = if reservation.deposit > gross {
            gross
        } else {
            reservation.deposit
        };
        let excess = reservation.deposit - credit;
        let due = gross - credit;

        env.storage().persistent().remove(&reservation_key);
        sale.total_reserved -= reservation.quantity;
        sale.available_keys -= reservation.quantity as i128;
        sale.proceeds = sale
            .proceeds
            .checked_add(subtotal)
            .ok_or(ReservationError::ArithmeticOverflow)?;
        // The deposit exits the liability: either applied as credit or refunded
        // as excess.  Either way, the buyer's deposit is no longer outstanding.
        sale.outstanding_deposits = sale
            .outstanding_deposits
            .saturating_sub(reservation.deposit);
        env.storage().persistent().set(&key, &sale);

        let payment_token: Address = env
            .storage()
            .instance()
            .get(&DataKey::PaymentToken)
            .ok_or(ReservationError::NotInitialized)?;
        let key_token: Address = env
            .storage()
            .instance()
            .get(&DataKey::KeyToken)
            .ok_or(ReservationError::NotInitialized)?;
        let contract = env.current_contract_address();
        if due > 0 {
            common::transfer_exact(&env, &payment_token, &buyer, &contract, due)
                .map_err(|_| ReservationError::UnsupportedToken)?;
        }
        if excess > 0 {
            common::transfer_exact(&env, &payment_token, &contract, &buyer, excess)
                .map_err(|_| ReservationError::UnsupportedToken)?;
        }
        let key_amount = reservation.quantity as i128;
        common::transfer_exact(&env, &key_token, &contract, &buyer, key_amount)
            .map_err(|_| ReservationError::UnsupportedToken)?;
        if protocol_fee > 0 {
            let treasury: Address = env
                .storage()
                .instance()
                .get(&DataKey::Treasury)
                .ok_or(ReservationError::NotInitialized)?;
            common::transfer_exact(&env, &payment_token, &contract, &treasury, protocol_fee)
                .map_err(|_| ReservationError::UnsupportedToken)?;
        }
        if royalty_fee > 0 {
            let recipient: Address = env
                .storage()
                .instance()
                .get(&DataKey::RoyaltyRecipient)
                .ok_or(ReservationError::NotInitialized)?;
            common::transfer_exact(&env, &payment_token, &contract, &recipient, royalty_fee)
                .map_err(|_| ReservationError::UnsupportedToken)?;
        }

        env.events().publish(
            (
                Symbol::new(&env, RESERVATION_CONVERTED_EVENT),
                buyer,
                key_id,
            ),
            ReservationEvent {
                quantity: reservation.quantity,
                amount: due,
            },
        );
        Ok(due)
    }

    /// Refunds unconverted deposits after the priority window closes.
    ///
    /// # Authorization
    ///
    /// `buyer` must authorize the call.
    ///
    /// # Errors
    ///
    /// - `ReservationError::SaleNotFound`
    /// - `ReservationError::ConversionWindowClosed`
    /// - `ReservationError::NoReservation`
    /// - `ReservationError::NotInitialized`
    /// - `ReservationError::UnsupportedToken`
    pub fn refund_unconverted(
        env: Env,
        buyer: Address,
        key_id: Address,
    ) -> Result<i128, ReservationError> {
        Self::require_initialized(&env)?;
        buyer.require_auth();
        let key = DataKey::Sale(key_id.clone());
        let mut sale: SaleConfig = env
            .storage()
            .persistent()
            .get(&key)
            .ok_or(ReservationError::SaleNotFound)?;
        if !sale.launch_configured || env.ledger().sequence() < sale.public_open_ledger {
            return Err(ReservationError::ConversionWindowClosed);
        }
        let reservation_key = DataKey::Reservation(buyer.clone(), key_id.clone());
        let reservation: Reservation = env
            .storage()
            .persistent()
            .get(&reservation_key)
            .ok_or(ReservationError::NoReservation)?;

        env.storage().persistent().remove(&reservation_key);
        sale.total_reserved -= reservation.quantity;
        // Full deposit exits: reduce liability before the transfer.
        sale.outstanding_deposits = sale
            .outstanding_deposits
            .saturating_sub(reservation.deposit);
        env.storage().persistent().set(&key, &sale);

        let payment_token: Address = env
            .storage()
            .instance()
            .get(&DataKey::PaymentToken)
            .ok_or(ReservationError::NotInitialized)?;
        common::transfer_exact(
            &env,
            &payment_token,
            &env.current_contract_address(),
            &buyer,
            reservation.deposit,
        )
        .map_err(|_| ReservationError::UnsupportedToken)?;

        env.events().publish(
            (Symbol::new(&env, RESERVATION_REFUNDED_EVENT), buyer, key_id),
            ReservationEvent {
                quantity: reservation.quantity,
                amount: reservation.deposit,
            },
        );
        Ok(reservation.deposit)
    }

    /// Public purchases only become available after the priority window.
    ///
    /// # Authorization
    ///
    /// `buyer` must authorize the call.
    ///
    /// # Errors
    ///
    /// - `ReservationError::InvalidAmount`
    /// - `ReservationError::SaleNotFound`
    /// - `ReservationError::ConversionNotOpen`
    /// - `ReservationError::InsufficientKeys`
    /// - `ReservationError::ArithmeticOverflow`
    /// - `ReservationError::NotInitialized`
    /// - `ReservationError::UnsupportedToken`
    pub fn public_buy(
        env: Env,
        buyer: Address,
        key_id: Address,
        quantity: u32,
    ) -> Result<i128, ReservationError> {
        Self::require_initialized(&env)?;
        buyer.require_auth();
        if quantity == 0 {
            return Err(ReservationError::InvalidAmount);
        }
        let key = DataKey::Sale(key_id.clone());
        let mut sale: SaleConfig = env
            .storage()
            .persistent()
            .get(&key)
            .ok_or(ReservationError::SaleNotFound)?;
        if !sale.launch_configured || env.ledger().sequence() < sale.public_open_ledger {
            return Err(ReservationError::ConversionNotOpen);
        }
        if sale.available_keys < quantity as i128 {
            return Err(ReservationError::InsufficientKeys);
        }
        let subtotal = (quantity as i128)
            .checked_mul(sale.launch_price)
            .ok_or(ReservationError::ArithmeticOverflow)?;
        let protocol_fee = Self::fee(subtotal, sale.protocol_fee_bps)?;
        let royalty_fee = Self::fee(subtotal, sale.royalty_bps)?;
        let gross = subtotal
            .checked_add(protocol_fee)
            .and_then(|v| v.checked_add(royalty_fee))
            .ok_or(ReservationError::ArithmeticOverflow)?;

        sale.available_keys -= quantity as i128;
        sale.proceeds = sale
            .proceeds
            .checked_add(subtotal)
            .ok_or(ReservationError::ArithmeticOverflow)?;
        env.storage().persistent().set(&key, &sale);

        let payment_token: Address = env
            .storage()
            .instance()
            .get(&DataKey::PaymentToken)
            .ok_or(ReservationError::NotInitialized)?;
        let key_token: Address = env
            .storage()
            .instance()
            .get(&DataKey::KeyToken)
            .ok_or(ReservationError::NotInitialized)?;
        let contract = env.current_contract_address();
        let key_amount = quantity as i128;
        common::transfer_exact(&env, &payment_token, &buyer, &contract, gross)
            .map_err(|_| ReservationError::UnsupportedToken)?;
        common::transfer_exact(&env, &key_token, &contract, &buyer, key_amount)
            .map_err(|_| ReservationError::UnsupportedToken)?;
        if protocol_fee > 0 {
            let treasury: Address = env
                .storage()
                .instance()
                .get(&DataKey::Treasury)
                .ok_or(ReservationError::NotInitialized)?;
            common::transfer_exact(&env, &payment_token, &contract, &treasury, protocol_fee)
                .map_err(|_| ReservationError::UnsupportedToken)?;
        }
        if royalty_fee > 0 {
            let recipient: Address = env
                .storage()
                .instance()
                .get(&DataKey::RoyaltyRecipient)
                .ok_or(ReservationError::NotInitialized)?;
            common::transfer_exact(&env, &payment_token, &contract, &recipient, royalty_fee)
                .map_err(|_| ReservationError::UnsupportedToken)?;
        }
        env.events().publish(
            (Symbol::new(&env, PUBLIC_PURCHASE_EVENT), buyer, key_id),
            ReservationEvent {
                quantity,
                amount: gross,
            },
        );
        Ok(gross)
    }

    /// Creator withdraws sale proceeds held after fees are paid out.
    ///
    /// # Deposit-solvency guard (INV-DEP-001, INV-DEP-002)
    ///
    /// `sale.proceeds` only accumulates from completed conversions and public
    /// purchases — it never includes buyer deposits.  Even so, this function
    /// performs an explicit balance-vs-liability check: if the contract's live
    /// payment-token balance minus `outstanding_deposits` is less than
    /// `sale.proceeds`, the proceeds value is capped to that safe headroom.
    /// This guards against any accounting edge-case where the two counters
    /// could diverge (e.g. failed token callbacks, non-standard tokens).
    /// # Authorization
    ///
    /// `creator` must authorize the call.
    ///
    /// # Errors
    ///
    /// - `ReservationError::SaleNotFound`
    /// - `ReservationError::Unauthorized`
    /// - `ReservationError::NotInitialized`
    /// - `ReservationError::ArithmeticOverflow` if a checked arithmetic operation overflows or underflows.
    /// - `ReservationError::UnsupportedToken`
    pub fn withdraw_proceeds(
        env: Env,
        creator: Address,
        key_id: Address,
    ) -> Result<i128, ReservationError> {
        Self::require_initialized(&env)?;
        let key = DataKey::Sale(key_id.clone());
        let mut sale: SaleConfig = env
            .storage()
            .persistent()
            .get(&key)
            .ok_or(ReservationError::SaleNotFound)?;
        if creator != sale.creator {
            return Err(ReservationError::Unauthorized);
        }
        creator.require_auth();

        let payment_token: Address = env
            .storage()
            .instance()
            .get(&DataKey::PaymentToken)
            .ok_or(ReservationError::NotInitialized)?;

        // Determine the maximum withdrawable amount: proceeds bounded by the
        // available balance after reserving the full outstanding-deposit
        // liability.
        let contract = env.current_contract_address();
        let contract_balance = token::Client::new(&env, &payment_token).balance(&contract);
        let safe_headroom = contract_balance.saturating_sub(sale.outstanding_deposits);
        let amount = sale.proceeds.min(safe_headroom);

        if amount == 0 {
            return Ok(0);
        }
        sale.proceeds = sale
            .proceeds
            .checked_sub(amount)
            .ok_or(ReservationError::ArithmeticOverflow)?;
        env.storage().persistent().set(&key, &sale);
        common::transfer_exact(&env, &payment_token, &contract, &creator, amount)
            .map_err(|_| ReservationError::UnsupportedToken)?;
        env.events().publish(
            (Symbol::new(&env, PROCEEDS_WITHDRAWN_EVENT), creator, key_id),
            ProceedsWithdrawnEvent { amount },
        );
        Ok(amount)
    }

    /// Returns the reservation of `buyer` for `key_id`, if any.
    pub fn get_reservation(env: Env, buyer: Address, key_id: Address) -> Option<Reservation> {
        env.storage()
            .persistent()
            .get(&DataKey::Reservation(buyer, key_id))
    }

    /// Returns the presale configuration of `key_id`, if any.
    pub fn get_sale(env: Env, key_id: Address) -> Option<SaleConfig> {
        env.storage().persistent().get(&DataKey::Sale(key_id))
    }

    fn fee(amount: i128, bps: u32) -> Result<i128, ReservationError> {
        amount
            .checked_mul(bps as i128)
            .and_then(|v| v.checked_div(common::bps::BPS_DENOMINATOR_I128))
            .ok_or(ReservationError::ArithmeticOverflow)
    }

    fn require_initialized(env: &Env) -> Result<(), ReservationError> {
        if env.storage().instance().has(&DataKey::Admin) {
            Ok(())
        } else {
            Err(ReservationError::NotInitialized)
        }
    }
}

#[cfg(test)]
mod event_tests {
    use super::*;
    use soroban_sdk::{
        testutils::{Address as _, Events, Ledger as _},
        token, TryFromVal,
    };

    struct Fixture {
        env: Env,
        client: PresaleReservationsContractClient<'static>,
        creator: Address,
        buyer: Address,
        key_id: Address,
        _payment_token: Address,
        _key_token: Address,
    }

    fn setup() -> Fixture {
        let env = Env::default();
        env.mock_all_auths();
        let admin = Address::generate(&env);
        let creator = Address::generate(&env);
        let buyer = Address::generate(&env);
        let key_id = Address::generate(&env);
        let payment_token = env
            .register_stellar_asset_contract_v2(Address::generate(&env))
            .address();
        let key_token = env
            .register_stellar_asset_contract_v2(Address::generate(&env))
            .address();
        let contract_id = env.register(PresaleReservationsContract, ());
        let client = PresaleReservationsContractClient::new(&env, &contract_id);
        client.initialize(
            &admin,
            &payment_token,
            &key_token,
            &Address::generate(&env),
            &Address::generate(&env),
        );
        token::StellarAssetClient::new(&env, &payment_token).mint(&buyer, &10_000);
        token::StellarAssetClient::new(&env, &key_token).mint(&creator, &100);
        Fixture {
            env,
            client,
            creator,
            buyer,
            key_id,
            _payment_token: payment_token,
            _key_token: key_token,
        }
    }

    fn topic_count(env: &Env, name: &str) -> u32 {
        let expected = Symbol::new(env, name);
        let mut count = 0;
        for (_, topics, _) in env.events().all().iter() {
            if let Some(first) = topics.get(0) {
                if Symbol::try_from_val(env, &first) == Ok(expected.clone()) {
                    count += 1;
                }
            }
        }
        count
    }

    #[test]
    fn test_initialize_emits_event() {
        let env = Env::default();
        env.mock_all_auths();
        let admin = Address::generate(&env);
        let payment_token = Address::generate(&env);
        let key_token = Address::generate(&env);
        let contract_id = env.register(PresaleReservationsContract, ());
        let client = PresaleReservationsContractClient::new(&env, &contract_id);
        client.initialize(
            &admin,
            &payment_token,
            &key_token,
            &Address::generate(&env),
            &Address::generate(&env),
        );
        assert_eq!(topic_count(&env, INITIALIZED_EVENT), 1);
        let (_, _, data) = env
            .events()
            .all()
            .get(env.events().all().len() - 1)
            .unwrap();
        let event = InitializedEvent::try_from_val(&env, &data).unwrap();
        assert_eq!(event.payment_token, payment_token);
        assert_eq!(event.key_token, key_token);
    }

    #[test]
    fn test_sale_lifecycle_emits_events_with_amounts() {
        let f = setup();

        f.client
            .open_reservations(&f.creator, &f.key_id, &10, &50, &100);
        assert_eq!(topic_count(&f.env, RESERVATIONS_OPENED_EVENT), 1);
        let (_, _, data) = f
            .env
            .events()
            .all()
            .get(f.env.events().all().len() - 1)
            .unwrap();
        let event = ReservationsOpenedEvent::try_from_val(&f.env, &data).unwrap();
        assert_eq!(event.deposit_per_key, 50);

        f.client
            .configure_launch(&f.creator, &f.key_id, &100, &5, &200, &0, &0, &0);
        assert_eq!(topic_count(&f.env, LAUNCH_CONFIGURED_EVENT), 1);
        let (_, _, data) = f
            .env
            .events()
            .all()
            .get(f.env.events().all().len() - 1)
            .unwrap();
        let event = LaunchConfiguredEvent::try_from_val(&f.env, &data).unwrap();
        assert_eq!(event.launch_price, 100);

        f.client.fund_keys(&f.creator, &f.key_id, &10);
        assert_eq!(topic_count(&f.env, KEYS_FUNDED_EVENT), 1);
        let (_, _, data) = f
            .env
            .events()
            .all()
            .get(f.env.events().all().len() - 1)
            .unwrap();
        let event = KeysFundedEvent::try_from_val(&f.env, &data).unwrap();
        assert_eq!((event.amount, event.available_keys), (10, 10));

        f.env.ledger().with_mut(|li| li.sequence_number = 200);
        let gross = f.client.public_buy(&f.buyer, &f.key_id, &2);
        assert_eq!(gross, 200);
        assert_eq!(topic_count(&f.env, PUBLIC_PURCHASE_EVENT), 1);
        let (_, _, data) = f
            .env
            .events()
            .all()
            .get(f.env.events().all().len() - 1)
            .unwrap();
        let event = ReservationEvent::try_from_val(&f.env, &data).unwrap();
        assert_eq!((event.quantity, event.amount), (2, 200));

        let withdrawn = f.client.withdraw_proceeds(&f.creator, &f.key_id);
        assert_eq!(withdrawn, 200);
        assert_eq!(topic_count(&f.env, PROCEEDS_WITHDRAWN_EVENT), 1);
        let (_, _, data) = f
            .env
            .events()
            .all()
            .get(f.env.events().all().len() - 1)
            .unwrap();
        let event = ProceedsWithdrawnEvent::try_from_val(&f.env, &data).unwrap();
        assert_eq!(event.amount, 200);
    }

    #[test]
    fn test_failed_call_emits_no_event() {
        let f = setup();
        f.client
            .open_reservations(&f.creator, &f.key_id, &10, &50, &100);
        let result = f.client.try_public_buy(&f.buyer, &f.key_id, &0);
        assert_eq!(result, Err(Ok(ReservationError::InvalidAmount)));
        assert_eq!(topic_count(&f.env, PUBLIC_PURCHASE_EVENT), 0);
    }
}
