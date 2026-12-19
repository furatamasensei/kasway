use laravel::errors::Status;

/// A refused checkout step. Wallets branch on `code`, so each one is part of the API.
#[derive(Debug, Clone, Copy, PartialEq, thiserror::Error, Status)]
pub enum CheckoutError {
    #[error("This invoice has no payment intent.")]
    #[status(404)]
    IntentNotFound,

    #[error("This invoice is no longer open.")]
    #[status(422)]
    InvoiceNotOpen,

    #[error("An active store entitlement is required.")]
    #[status(402)]
    EntitlementRequired,

    #[error("This payment intent has expired.")]
    #[status(422)]
    IntentExpired,

    #[error("This payment intent no longer accepts payments.")]
    #[status(422)]
    IntentNotAcceptingPayments,

    #[error("A different transaction was already submitted for this invoice.")]
    #[status(422)]
    TransactionAlreadySubmitted,
}

impl CheckoutError {
    pub fn code(self) -> &'static str {
        match self {
            Self::IntentNotFound => "KPR1_INTENT_NOT_FOUND",
            Self::InvoiceNotOpen => "KPR1_INVOICE_NOT_OPEN",
            Self::EntitlementRequired => "KPR1_STORE_ENTITLEMENT_REQUIRED",
            Self::IntentExpired => "KPR1_INTENT_EXPIRED",
            Self::IntentNotAcceptingPayments => "KPR1_INTENT_NOT_ACCEPTING_PAYMENTS",
            Self::TransactionAlreadySubmitted => "KPR1_TX_ID_ALREADY_SUBMITTED",
        }
    }
}
