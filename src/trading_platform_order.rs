service_sdk::macros::use_my_sb_entity_protobuf_model!();

/// Kind of a trade request on a trading platform, normalised across platforms.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, ::prost::Enumeration)]
#[repr(i32)]
pub enum TradingPlatformOrderKind {
    Unknown = 0,
    /// Market order that opens or adds to a position.
    Market = 1,
    /// Market order that closes a position.
    Close = 2,
    /// Pending order placed: limit, stop, stop limit.
    Pending = 3,
    /// New price, stop loss or take profit of a position or a pending order.
    Modify = 4,
    /// Pending order removed.
    Cancel = 5,
    /// Pending order the platform triggered.
    PendingFill = 6,
    /// Position the platform closed at its stop loss.
    StopLoss = 7,
    /// Position the platform closed at its take profit.
    TakeProfit = 8,
}

/// What the platform did with a trade request.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, ::prost::Enumeration)]
#[repr(i32)]
pub enum TradingPlatformOrderOutcome {
    /// Accepted; also the reading of records published before the field existed.
    Confirmed = 0,
    /// Refused when sent.
    Rejected = 1,
    /// Accepted earlier, then not carried out when the platform tried to execute it.
    Failed = 2,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, ::prost::Enumeration)]
#[repr(i32)]
pub enum TradingPlatformOrderSide {
    Unknown = 0,
    Buy = 1,
    Sell = 2,
}

/// One trade request on a trading platform account: sent by a client from a terminal, or
/// executed by the platform on its own (`PendingFill`, `StopLoss`, `TakeProfit`).
/// Delivery is at-least-once: consumers dedupe by `id`.
#[allow(clippy::derive_partial_eq_without_eq)]
#[my_sb_entity_protobuf_model(topic_id = "trading-platform-order")]
#[derive(Clone, PartialEq, ::prost::Message)]
pub struct TradingPlatformOrderSbModel {
    /// Stable per platform record: the same request always yields the same id.
    #[prost(string, tag = "1")]
    pub id: String,

    #[prost(int32, tag = "2")]
    pub platform_id: i32,

    #[prost(string, tag = "3")]
    pub platform_account_id: String,

    /// Unix microseconds.
    #[prost(int64, tag = "4")]
    pub occurred_at: i64,

    /// IP the request was sent from; empty for a request the platform executes on its own.
    #[prost(string, tag = "5")]
    pub ip: String,

    /// Platform installation id of the sending terminal; empty when the platform does not report it.
    #[prost(string, tag = "6")]
    pub device_id: String,

    #[prost(enumeration = "TradingPlatformOrderKind", tag = "7")]
    pub kind: i32,

    #[prost(enumeration = "TradingPlatformOrderSide", tag = "8")]
    pub side: i32,

    #[prost(string, tag = "9")]
    pub symbol: String,

    /// Lots.
    #[prost(double, tag = "10")]
    pub volume: f64,

    /// Platform id of the position or order the request refers to; empty for a new order.
    #[prost(string, tag = "11")]
    pub ticket: String,

    /// The platform record as received, kept for review and re-parsing.
    #[prost(string, tag = "12")]
    pub source_text: String,

    #[prost(enumeration = "TradingPlatformOrderOutcome", tag = "13")]
    pub outcome: i32,

    /// Why the platform refused or failed the request, as it words it; empty when confirmed.
    #[prost(string, tag = "14")]
    pub reason: String,
}
