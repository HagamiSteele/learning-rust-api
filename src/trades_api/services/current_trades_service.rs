use crate::infrastructure::repositories::trades::{Trade, TradeSource};
use crate::middleware::ApiError;

pub async fn get_aggregated_trades() {}

pub async fn cache_trades(source: &impl TradeSource) {}
