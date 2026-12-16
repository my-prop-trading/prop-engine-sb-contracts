service_sdk::macros::use_my_sb_entity_protobuf_model!();

#[derive(Clone, PartialEq, ::prost::Message)]
#[my_sb_entity_protobuf_model(topic_id = "payment-subscription-webhook")]
pub struct PaymentSubscriptionWebhook {
    #[prost(string, tag = "1")]
    pub subscription_id: String,
    #[prost(enumeration = "SubscriptionEvent", tag = "2")]
    pub subscription_event: i32,
    #[prost(string, tag = "3")]
    pub buyer_email: String,
    #[prost(double, tag = "4")]
    pub product_price: f64,
    #[prost(string, tag = "5")]
    pub product_currency: String,
    #[prost(string, tag = "6")]
    pub product_code: String,
    #[prost(int64, optional, tag = "7")]
    pub started_at: Option<i64>,
    #[prost(int64, optional, tag = "8")]
    pub expires_at: Option<i64>,
    #[prost(string, optional, tag = "9")]
    pub buyer_id: Option<String>,
    // proto3 default = 0 = Unspecified — означает "провайдер не указан".
    // Consumer'ы НЕ должны интерпретировать Unspecified как Billerix или другой конкретный
    // провайдер: это самостоятельный legitimate state. Publisher'ы (billerix-webhook,
    // solidgate-webhook) обязаны проставлять конкретный provider явно.
    #[prost(enumeration = "PaymentProvider", tag = "10")]
    pub provider: i32,
    /// Scheduled/effective cancellation timestamp (unix micros), when known. For a subscription
    /// cancelled at the end of its billing period the status stays active (Create/Renew) while this
    /// carries the future effective-cancel date so the UI can show "cancels on <date>". None when
    /// not applicable.
    #[prost(int64, optional, tag = "11")]
    pub cancelled_at: Option<i64>,
    /// Customer-facing payment method used for this subscription, as reported by the provider
    /// (e.g. "card", "paypal"). Normalized to lowercase by the publisher. None when the provider
    /// does not expose it (e.g. Billerix subscription webhooks carry no payment method).
    #[prost(string, optional, tag = "12")]
    pub payment_method: Option<String>,
    /// Seller-side price the subscription was sold at: `price_id` of its order metadata.
    /// None when the provider did not report it yet or the seller sets none.
    #[prost(string, optional, tag = "13")]
    pub price_id: Option<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, ::prost::Enumeration)]
#[repr(i32)]
pub enum SubscriptionEvent {
    Renew = 0,
    Suspend = 1,
    Disable = 2,
    Block = 3,
    Create = 4,
    /// First charge not confirmed yet.
    Pending = 5,
    /// First charge never succeeded; the subscription never became active.
    Expire = 6,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, ::prost::Enumeration)]
#[repr(i32)]
pub enum PaymentProvider {
    Unspecified = 0,
    Billerix = 1,
    SolidGate = 2,
}
