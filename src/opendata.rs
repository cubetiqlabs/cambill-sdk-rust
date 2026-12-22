//! CamBill's public statistics (`/v1/opendata`, no API key required).

use std::time::Duration;

use serde::{Deserialize, Serialize};
use url::Url;

use crate::config::{DEFAULT_BASE_URL, normalize_base_url};
use crate::error::{Error, Result};
use crate::transport::public_get;
use crate::types::Mode;

/// One frozen snapshot a day. Money is in minor units, dates are UTC.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct OpenData {
    /// Live or test statistics.
    pub mode: Mode,
    /// The snapshot's day, `YYYY-MM-DD`.
    pub day: String,
    /// Figures stop at 00:00 UTC of this day.
    #[serde(default)]
    pub through: String,
    /// When it was made.
    #[serde(default)]
    pub generated_at: String,
    /// Days covered by the daily series.
    #[serde(default)]
    pub window_days: u32,
    /// Merchant counts.
    #[serde(default)]
    pub merchants: OpenDataMerchants,
    /// Payment counts.
    #[serde(default)]
    pub payments: OpenDataPayments,
    /// Invoice counts.
    #[serde(default)]
    pub invoices: OpenDataInvoices,
    /// Active subscriptions.
    #[serde(default)]
    pub active_subscriptions: i64,
    /// Settled money per currency.
    #[serde(default)]
    pub volume: Vec<OpenDataVolume>,
    /// Activity per day; days with none are left out.
    #[serde(default)]
    pub daily: Vec<OpenDataDay>,
    /// Settled money per day and currency.
    #[serde(default)]
    pub daily_volume: Vec<OpenDataDayVolume>,
    /// Payments per method.
    #[serde(default)]
    pub methods: Vec<OpenDataMethod>,
    /// New merchants per week.
    #[serde(default)]
    pub merchant_growth: Vec<OpenDataWeek>,
    /// True when money is left out: too few merchants have settled a payment.
    #[serde(default)]
    pub volume_withheld: bool,
    /// Merchants that have settled a payment (money is shown from 5).
    #[serde(default)]
    pub settling_merchants: i64,
    /// AI apps connected through MCP. `None` in older snapshots.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub agents: Option<OpenDataAgents>,
}

/// Merchant counts.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct OpenDataMerchants {
    /// All merchants.
    pub total: i64,
    /// Verified merchants.
    pub verified: i64,
    /// New in 30 days.
    pub new_30d: i64,
}

/// Payment counts.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct OpenDataPayments {
    /// Settled, all time.
    pub settled: i64,
    /// Settled in 30 days.
    pub settled_30d: i64,
    /// Created in 30 days.
    pub created_30d: i64,
    /// Settled over created, in basis points.
    pub success_rate_bps_30d: i64,
}

/// Invoice counts.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct OpenDataInvoices {
    /// Issued in 30 days.
    pub issued_30d: i64,
    /// Paid in 30 days.
    pub paid_30d: i64,
}

/// Settled money in one currency.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct OpenDataVolume {
    /// Currency, or a group such as `other`.
    pub currency: String,
    /// Payments.
    pub payments: i64,
    /// Minor units, all time.
    pub amount: i64,
    /// Minor units, 30 days.
    pub amount_30d: i64,
}

/// One day's activity.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct OpenDataDay {
    /// `YYYY-MM-DD`.
    pub date: String,
    /// Payments settled.
    pub payments: i64,
    /// Invoices issued.
    pub invoices_issued: i64,
    /// Invoices paid.
    pub invoices_paid: i64,
}

/// One day's settled money in one currency.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct OpenDataDayVolume {
    /// `YYYY-MM-DD`.
    pub date: String,
    /// Currency.
    pub currency: String,
    /// Payments.
    pub payments: i64,
    /// Minor units.
    pub amount: i64,
}

/// Payments by one method.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct OpenDataMethod {
    /// Method name.
    pub method: String,
    /// Payments.
    pub payments: i64,
}

/// New merchants in one week.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct OpenDataWeek {
    /// The Monday, UTC.
    pub week: String,
    /// New merchants.
    pub new: i64,
}

/// MCP usage, as counts only.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct OpenDataAgents {
    /// True when fewer than 5 people have connected an app.
    pub withheld: bool,
    /// Connected apps.
    pub connections: i64,
    /// New in 30 days.
    pub new_30d: i64,
    /// Requests in 30 days.
    pub requests_30d: i64,
    /// Tool calls in 30 days.
    pub tool_calls_30d: i64,
    /// Errors in 30 days.
    pub errors_30d: i64,
    /// Calls per tool.
    pub tools: Vec<OpenDataTool>,
    /// Usage per day.
    pub daily: Vec<OpenDataAgentDay>,
}

/// Calls to one MCP tool.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct OpenDataTool {
    /// Tool name.
    pub tool: String,
    /// Calls.
    pub calls: i64,
}

/// One day's MCP usage.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct OpenDataAgentDay {
    /// `YYYY-MM-DD`.
    pub date: String,
    /// Requests.
    pub requests: i64,
    /// Tool calls.
    pub tool_calls: i64,
    /// Errors.
    pub errors: i64,
}

/// Options for [`get_open_data`] and [`list_open_data_days`].
#[derive(Debug, Clone, Default)]
pub struct OpenDataOptions {
    /// A past snapshot (`YYYY-MM-DD`); the newest when unset.
    pub day: Option<String>,
    /// Live (default) or test statistics.
    pub mode: Option<Mode>,
    /// Overrides [`DEFAULT_BASE_URL`].
    pub base_url: Option<String>,
    /// Defaults to [`crate::DEFAULT_KHQR_TIMEOUT`], 15s.
    pub timeout: Option<Duration>,
    /// Optional custom `reqwest::Client`.
    pub http_client: Option<reqwest::Client>,
}

/// Returns the newest snapshot, or the one for `opts.day`.
pub async fn get_open_data(opts: Option<&OpenDataOptions>) -> Result<OpenData> {
    let day = opts.and_then(|o| o.day.as_deref());
    if day.is_some_and(|d| !is_day(d)) {
        return Err(Error::InvalidInput("day must be YYYY-MM-DD".to_owned()));
    }
    let raw = read("/v1/opendata", day, opts).await?;
    Ok(serde_json::from_slice(&raw)?)
}

/// Returns the days that have a snapshot, newest first. `opts.day` is ignored.
pub async fn list_open_data_days(opts: Option<&OpenDataOptions>) -> Result<Vec<String>> {
    #[derive(Deserialize)]
    struct Days {
        data: Vec<String>,
    }
    let raw = read("/v1/opendata/days", None, opts).await?;
    Ok(serde_json::from_slice::<Days>(&raw)?.data)
}

async fn read(path: &str, day: Option<&str>, opts: Option<&OpenDataOptions>) -> Result<Vec<u8>> {
    let base = normalize_base_url(
        opts.and_then(|o| o.base_url.as_deref())
            .unwrap_or(DEFAULT_BASE_URL),
    )?;
    let mut url = Url::parse(&format!("{base}{path}"))
        .map_err(|e| Error::InvalidConfig(format!("failed to build open data URL: {e}")))?;
    if let Some(day) = day {
        url.query_pairs_mut().append_pair("day", day);
    }
    if let Some(mode) = opts.and_then(|o| o.mode) {
        let mode = match mode {
            Mode::Test => "test",
            Mode::Live => "live",
        };
        url.query_pairs_mut().append_pair("mode", mode);
    }
    public_get(
        url.as_str(),
        opts.and_then(|o| o.timeout),
        opts.and_then(|o| o.http_client.as_ref()),
    )
    .await
}

fn is_day(s: &str) -> bool {
    s.len() == 10
        && s.bytes().enumerate().all(|(i, b)| match i {
            4 | 7 => b == b'-',
            _ => b.is_ascii_digit(),
        })
}
