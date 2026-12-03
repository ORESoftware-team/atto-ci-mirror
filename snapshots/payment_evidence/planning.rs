//! Synthetic payment accounting plan. Not a spend authorization or database adapter.
use crate::payment::{Amounts, Command, Context, Decision, Error, Key, Outcome, Payment};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Accounts {
    pub available: i64,
    pub reserved: i64,
    pub captured: i64,
    pub settled: i64,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Posting {
    pub account: i64,
    pub asset: u32,
    pub minor: i128,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Plan {
    key: Key,
    operation: i64,
    command: Command,
    postings: [Posting; 2],
}

impl Plan {
    pub const fn key(&self) -> Key {
        self.key
    }

    pub const fn operation(&self) -> i64 {
        self.operation
    }

    pub const fn postings(&self) -> &[Posting; 2] {
        &self.postings
    }

    /// Canonical v1 operation binding, fixed width, big endian. Writer epochs
    /// are intentionally absent so evidence survives legitimate reactivation.
    /// This is a message to authenticate, not a signature or a hash.
    pub fn binding(&self) -> Vec<u8> {
        let (tag, amount) = match self.command {
            Command::Authorize(a) => (1, a),
            Command::Capture(a) => (2, a),
            Command::Release(a) => (3, a),
            Command::Settle(a) => (4, a),
            Command::Refund(a) => (5, a),
        };
        let mut bytes = b"AH-PAYMENT-PLAN-V1\0".to_vec();
        for value in [self.key.entity, self.key.payment, self.key.asset] {
            bytes.extend_from_slice(&value.to_be_bytes());
        }
        bytes.extend_from_slice(&self.operation.to_be_bytes());
        bytes.push(tag);
        bytes.extend_from_slice(&amount.to_be_bytes());
        for posting in self.postings {
            bytes.extend_from_slice(&posting.account.to_be_bytes());
            bytes.extend_from_slice(&posting.asset.to_be_bytes());
            bytes.extend_from_slice(&posting.minor.to_be_bytes());
        }
        bytes
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Admission {
    New(Plan),
    Replay(Outcome),
}

/// A fixed account mapping belongs to the trusted configuration of one
/// payment. No caller-supplied posting arrays or per-command account overrides.
pub struct PlannedPayment {
    payment: Payment,
    accounts: Accounts,
    asset: u32,
}

impl PlannedPayment {
    pub fn new(key: Key, accounts: Accounts) -> Result<Self, Error> {
        let ids = [
            accounts.available,
            accounts.reserved,
            accounts.captured,
            accounts.settled,
        ];
        if key.entity > i64::MAX as u64
            || key.payment > i64::MAX as u64
            || ids.iter().any(|&id| id <= 0)
            || ids.iter().enumerate().any(|(i, id)| ids[..i].contains(id))
        {
            return Err(Error::InvalidIdentity);
        }
        let asset = u32::try_from(key.asset).map_err(|_| Error::InvalidIdentity)?;
        Ok(Self {
            payment: Payment::new(key)?,
            accounts,
            asset,
        })
    }

    pub fn context(&self) -> Context {
        self.payment.context()
    }

    pub fn amounts(&self) -> Amounts {
        self.payment.amounts()
    }

    /// Only a newly admitted, validated command produces a new posting plan.
    /// A replay is a status lookup, never authorization to dispatch again.
    pub fn begin(
        &mut self,
        ctx: Context,
        operation: i64,
        command: Command,
    ) -> Result<Admission, Error> {
        let id = operation_id(operation)?;
        let (from, to, amount) = match command {
            Command::Authorize(a) => (self.accounts.available, self.accounts.reserved, a),
            Command::Capture(a) => (self.accounts.reserved, self.accounts.captured, a),
            Command::Release(a) => (self.accounts.reserved, self.accounts.available, a),
            Command::Settle(a) => (self.accounts.captured, self.accounts.settled, a),
            Command::Refund(a) => (self.accounts.settled, self.accounts.available, a),
        };
        if amount <= 0 {
            return Err(Error::InvalidAmount);
        }
        let outcome = self.payment.begin(ctx, id, command)?;
        if outcome != Outcome::Admitted {
            return Ok(Admission::Replay(outcome));
        }
        Ok(Admission::New(Plan {
            key: ctx.key,
            operation,
            command,
            postings: [
                Posting {
                    account: from,
                    asset: self.asset,
                    minor: -amount,
                },
                Posting {
                    account: to,
                    asset: self.asset,
                    minor: amount,
                },
            ],
        }))
    }

    pub fn reactivate(&mut self) -> Result<Context, Error> {
        self.payment.reactivate()
    }

    pub fn mark_uncertain(&mut self, ctx: Context, operation: i64) -> Result<Outcome, Error> {
        self.payment.mark_uncertain(ctx, operation_id(operation)?)
    }

    /// Simulation only: the decision is not authenticated. The caller must
    /// validate evidence and commit the ledger effect and state atomically
    /// before advancing this local reducer in a durable integration.
    pub fn resolve(
        &mut self,
        ctx: Context,
        operation: i64,
        command: Command,
        decision: Decision,
    ) -> Result<Outcome, Error> {
        self.payment
            .resolve(ctx, operation_id(operation)?, command, decision)
    }
}

fn operation_id(operation: i64) -> Result<u128, Error> {
    if operation <= 0 {
        return Err(Error::InvalidIdentity);
    }
    Ok(operation as u128)
}
