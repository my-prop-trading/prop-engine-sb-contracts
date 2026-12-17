service_sdk::macros::use_my_sb_entity_protobuf_model!();

/// PROP25-2928: the client confirmed the email by the link (published once per confirmation by
/// the trader credentials service). Not published for clients registered before the release.
#[derive(Clone, PartialEq, ::prost::Message)]
#[my_sb_entity_protobuf_model(topic_id = "client-email-verified")]
pub struct ClientEmailVerifiedSbModel {
    #[prost(string, tag = "1")]
    pub client_id: String,

    #[prost(string, tag = "2")]
    pub brand_id: String,

    /// Unix microseconds.
    #[prost(int64, tag = "3")]
    pub verified_at: i64,
}
