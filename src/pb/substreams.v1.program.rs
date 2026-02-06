// @generated
#[allow(clippy::derive_partial_eq_without_eq)]
#[derive(Clone, PartialEq, ::prost::Message)]
pub struct Data {
    #[prost(message, repeated, tag="1")]
    pub initial_buy_executed_event_list: ::prost::alloc::vec::Vec<InitialBuyExecutedEvent>,
    #[prost(message, repeated, tag="2")]
    pub pool_created_event_list: ::prost::alloc::vec::Vec<PoolCreatedEvent>,
    #[prost(message, repeated, tag="3")]
    pub token_bought_event_list: ::prost::alloc::vec::Vec<TokenBoughtEvent>,
    #[prost(message, repeated, tag="4")]
    pub token_sold_event_list: ::prost::alloc::vec::Vec<TokenSoldEvent>,
}
#[allow(clippy::derive_partial_eq_without_eq)]
#[derive(Clone, PartialEq, ::prost::Message)]
pub struct InitialBuyExecutedEvent {
    #[prost(string, tag="1")]
    pub trx_hash: ::prost::alloc::string::String,
    #[prost(string, tag="2")]
    pub pool: ::prost::alloc::string::String,
    #[prost(string, tag="3")]
    pub creator: ::prost::alloc::string::String,
    #[prost(uint64, tag="4")]
    pub stable_amount: u64,
    #[prost(uint64, tag="5")]
    pub tokens_received: u64,
    #[prost(bool, tag="6")]
    pub is_locked: bool,
    #[prost(uint64, tag="7")]
    pub new_price: u64,
}
#[allow(clippy::derive_partial_eq_without_eq)]
#[derive(Clone, PartialEq, ::prost::Message)]
pub struct PoolCreatedEvent {
    #[prost(string, tag="1")]
    pub trx_hash: ::prost::alloc::string::String,
    #[prost(string, tag="2")]
    pub pool: ::prost::alloc::string::String,
    #[prost(string, tag="3")]
    pub project_mint: ::prost::alloc::string::String,
    #[prost(string, tag="4")]
    pub creator: ::prost::alloc::string::String,
    #[prost(string, tag="5")]
    pub pair_token: ::prost::alloc::string::String,
    #[prost(uint64, tag="6")]
    pub start_price: u64,
    #[prost(uint64, tag="7")]
    pub end_price: u64,
    #[prost(uint64, tag="8")]
    pub require_raise_usd: u64,
    #[prost(bool, tag="9")]
    pub has_wallet_limits: bool,
    #[prost(string, tag="10")]
    pub dex_type: ::prost::alloc::string::String,
}
#[allow(clippy::derive_partial_eq_without_eq)]
#[derive(Clone, PartialEq, ::prost::Message)]
pub struct TokenBoughtEvent {
    #[prost(string, tag="1")]
    pub trx_hash: ::prost::alloc::string::String,
    #[prost(string, tag="2")]
    pub pool: ::prost::alloc::string::String,
    #[prost(string, tag="3")]
    pub buyer: ::prost::alloc::string::String,
    #[prost(string, tag="4")]
    pub recipient: ::prost::alloc::string::String,
    #[prost(uint64, tag="5")]
    pub stable_amount_in: u64,
    #[prost(uint64, tag="6")]
    pub project_tokens_out: u64,
    #[prost(bool, tag="7")]
    pub is_locked: bool,
    #[prost(uint64, tag="8")]
    pub new_price: u64,
}
#[allow(clippy::derive_partial_eq_without_eq)]
#[derive(Clone, PartialEq, ::prost::Message)]
pub struct TokenSoldEvent {
    #[prost(string, tag="1")]
    pub trx_hash: ::prost::alloc::string::String,
    #[prost(string, tag="2")]
    pub pool: ::prost::alloc::string::String,
    #[prost(string, tag="3")]
    pub seller: ::prost::alloc::string::String,
    #[prost(string, tag="4")]
    pub recipient: ::prost::alloc::string::String,
    #[prost(uint64, tag="5")]
    pub project_amount_in: u64,
    #[prost(uint64, tag="6")]
    pub stable_amount_out: u64,
    #[prost(bool, tag="7")]
    pub from_locked: bool,
    #[prost(uint64, tag="8")]
    pub new_price: u64,
}
// @@protoc_insertion_point(module)
