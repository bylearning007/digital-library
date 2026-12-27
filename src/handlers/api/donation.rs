use axum::{
    extract::{State, Json},
    response::Json as AxumJson,
};
use serde::Deserialize;
use serde_json::json;
use crate::{state::AppState, errors::AppResult};
use crate::models::donation::{NewDonationInput, Donation};

// POST /api/donasi/process
pub async fn process(
    State(state): State<AppState>,
    AxumJson(input): AxumJson<NewDonationInput>,
) -> AppResult<AxumJson<serde_json::Value>> {
    let _donation = Donation::create(&state.db, &input).await?;
    let total = Donation::total_completed(&state.db).await.unwrap_or(0);

    Ok(AxumJson(json!({
        "success": true,
        "message": "Terima kasih atas donasi Anda",
        "total_donated": total
    })))
}

// GET /api/donasi
pub async fn info(
    State(state): State<AppState>,
) -> AppResult<AxumJson<serde_json::Value>> {
    let total = Donation::total_completed(&state.db).await.unwrap_or(0);

    Ok(AxumJson(json!({
        "success": true,
        "donation_enabled": state.config.donation_enabled,
        "total_donated": total,
        "methods": {
            "paypal": state.config.donation_paypal_url,
            "saweria": state.config.donation_saweria_url,
            "trakteer": state.config.donation_trakteer_url,
            "bank_transfer": {
                "bank": state.config.donation_bank_name,
                "account": state.config.donation_bank_account,
                "holder": state.config.donation_bank_holder,
            }
        }
    })))
}
