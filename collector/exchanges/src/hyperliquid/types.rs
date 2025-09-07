use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::HashMap;

#[derive(Debug, Serialize, Deserialize)]
pub struct InfoRequest {
    #[serde(rename = "type")]
    pub request_type: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub coin: Option<String>,
    #[serde(rename = "startTime", skip_serializing_if = "Option::is_none")]
    pub start_time: Option<i64>,
    #[serde(rename = "endTime", skip_serializing_if = "Option::is_none")]
    pub end_time: Option<i64>,
}

#[derive(Debug, Deserialize)]
pub struct AssetInfo {
    pub name: String,
    #[serde(rename = "szDecimals")]
    pub sz_decimals: u8,
    #[serde(rename = "maxLeverage")]
    pub max_leverage: u8,
    #[serde(rename = "marginTableId")]
    pub margin_table_id: Option<u32>,
}

#[derive(Debug, Deserialize)]
pub struct MetaResponse {
    pub universe: Vec<AssetInfo>,
    #[serde(rename = "marginTables")]
    pub margin_tables: Option<Value>,
}

#[derive(Debug, Deserialize)]
pub struct AssetContext {
    #[serde(rename = "dayNtlVlm")]
    pub day_ntl_vlm: Option<String>,
    pub funding: Option<String>,
    #[serde(rename = "impactPxs")]
    pub impact_pxs: Option<Vec<String>>,
    #[serde(rename = "markPx")]
    pub mark_px: Option<String>,
    #[serde(rename = "midPx")]
    pub mid_px: Option<String>,
    #[serde(rename = "openInterest")]
    pub open_interest: Option<String>,
    #[serde(rename = "oraclePx")]
    pub oracle_px: Option<String>,
    pub premium: Option<String>,
    #[serde(rename = "prevDayPx")]
    pub prev_day_px: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct MetaAndAssetCtxResponse(pub MetaResponse, pub Vec<AssetContext>);

#[derive(Debug, Deserialize)]
pub struct FundingHistoryItem {
    pub coin: String,
    #[serde(rename = "fundingRate")]
    pub funding_rate: String,
    pub premium: String,
    pub time: i64,
}

#[derive(Debug, Deserialize)]
pub struct PredictedFunding {
    #[serde(rename = "fundingRate")]
    pub funding_rate: String,
    #[serde(rename = "nextFundingTime")]
    pub next_funding_time: i64,
    #[serde(rename = "fundingIntervalHours")]
    pub funding_interval_hours: Option<i32>,
}

pub type PredictedFundingsResponse = Vec<(String, Vec<(String, PredictedFunding)>)>;

#[derive(Debug, Deserialize)]
pub struct AllMidsResponse {
    pub mids: HashMap<String, String>,
}

#[derive(Debug, Serialize)]
pub struct WsSubscription {
    pub method: String,
    pub subscription: WsSubscriptionDetails,
}

#[derive(Debug, Serialize)]
pub struct WsSubscriptionDetails {
    #[serde(rename = "type")]
    pub subscription_type: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub coin: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct WsMessage {
    pub channel: String,
    pub data: Value,
}