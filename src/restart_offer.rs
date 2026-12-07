service_sdk::macros::use_my_sb_entity_protobuf_model!();

/// What happened to a Challenge Restart offer (PROP25-2819).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, ::prost::Enumeration)]
#[repr(i32)]
pub enum RestartOfferEventKind {
    Unknown = 0,
    /// The offer opened right after the account failed: price fixed, window started.
    Created = 1,
    /// The offer was returned to the trader app for the first time. Sent once per offer.
    Shown = 2,
    /// The trader clicked Restart and got a payment page. Sent on every such click, a reused
    /// order included.
    Clicked = 3,
    /// The Restart order was paid and the new account was created. Closes the offer.
    Paid = 4,
}

/// A Challenge Restart offer event (PROP25-2819), published by trader-accounts, the owner of the
/// offer. One topic for the whole offer lifecycle: the bell notifications and ActiveCampaign
/// read the same stream. Expiry has no event: `expires_at` is known from `Created`.
///
/// Delivery is at-least-once: consumers dedupe by (`failed_trader_account_id`, `kind`), and for
/// `Clicked` also by `id`.
#[allow(clippy::derive_partial_eq_without_eq)]
#[my_sb_entity_protobuf_model(topic_id = "restart-offer")]
#[derive(Clone, PartialEq, ::prost::Message)]
pub struct RestartOfferSbModel {
    /// Unique per event.
    #[prost(string, tag = "1")]
    pub id: String,

    #[prost(enumeration = "RestartOfferEventKind", tag = "2")]
    pub kind: i32,

    /// The failed account the offer belongs to; also the key of the offer.
    #[prost(string, tag = "3")]
    pub failed_trader_account_id: String,

    #[prost(string, tag = "4")]
    pub client_id: String,

    #[prost(string, tag = "5")]
    pub brand: String,

    /// Phase the Restart account starts in: the phase the account failed (1 or 2).
    #[prost(int32, tag = "6")]
    pub phase: i32,

    /// Restart price, fixed when the offer opened.
    #[prost(double, tag = "7")]
    pub price: f64,

    /// Package list price when the offer opened.
    #[prost(double, tag = "8")]
    pub list_price: f64,

    #[prost(string, tag = "9")]
    pub currency: String,

    #[prost(string, tag = "10")]
    pub trading_package_id: String,

    #[prost(string, tag = "11")]
    pub trading_package_title: String,

    /// The original order had add-ons, which the Restart does not include.
    #[prost(bool, tag = "12")]
    pub had_addons: bool,

    /// End of the offer window, unix microseconds.
    #[prost(int64, tag = "13")]
    pub expires_at: i64,

    /// Restart order. Set from `Clicked` on.
    #[prost(string, optional, tag = "14")]
    pub order_id: Option<String>,

    /// The new account. Set on `Paid` only.
    #[prost(string, optional, tag = "15")]
    pub restart_trader_account_id: Option<String>,

    /// When it happened, unix microseconds.
    #[prost(int64, tag = "16")]
    pub created_at: i64,
}
