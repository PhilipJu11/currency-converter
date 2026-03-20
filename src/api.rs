use anyhow::{Context, Result};
use serde::Deserialize;
use std::collections::BTreeMap;

const BASE_URL: &str = "https://api.frankfurter.dev/v1";

#[derive(Debug, Deserialize)]
pub struct ExchangeRates {
    #[allow(dead_code)]
    pub amount: f64,
    #[allow(dead_code)]
    pub base: String,
    pub date: String,
    pub rates: BTreeMap<String, f64>,
}

pub type CurrencyList = BTreeMap<String, String>;

pub async fn fetch_rates(base: &str, symbols: Option<&[String]>) -> Result<ExchangeRates> {
    let mut url = format!("{BASE_URL}/latest?base={base}");
    if let Some(syms) = symbols {
        url.push_str(&format!("&symbols={}", syms.join(",")));
    }

    let response: ExchangeRates = reqwest::get(&url)
        .await
        .context("Failed to connect to exchange rate API")?
        .json()
        .await
        .context("Failed to parse exchange rate response")?;

    Ok(response)
}

pub async fn fetch_currencies() -> Result<CurrencyList> {
    let url = format!("{BASE_URL}/currencies");

    let response: CurrencyList = reqwest::get(&url)
        .await
        .context("Failed to connect to exchange rate API")?
        .json()
        .await
        .context("Failed to parse currencies response")?;

    Ok(response)
}
