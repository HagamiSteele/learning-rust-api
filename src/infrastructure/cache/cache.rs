use chrono::{DateTime, Utc};
use std::collections::HashMap;

use crate::domain::Exchange;
use crate::infrastructure::repositories::trades::{GroupedTrades, SourceType, Trade};

const LOOKBACK_SECONDS: i32 = 10;

pub struct TradeCache {
    done_trades: HashMap<GroupedTradesKey, GroupedTrades>,
    live_trades: HashMap<LiveTradesKey, Trade>,
}

#[derive(Hash, Eq, PartialEq)]
pub struct LiveTradesKey {
    exchange: Exchange,
    source_type: SourceType,
    trade_id: i64,
}

#[derive(Hash, Eq, PartialEq)]
pub struct GroupedTradesKey {
    start_time: DateTime<Utc>,
    source_type: String,
    area: String,
}

impl TradeCache {
    pub fn apply_trades(
        &mut self,
        exchange: Exchange,
        source_type: SourceType,
        trades: Vec<Trade>,
    ) {
        for trade in trades {
            let key = LiveTradesKey {
                exchange: exchange,
                source_type: source_type,
                trade_id: trade.trade_id,
            };
        }
    }
}
