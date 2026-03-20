# Currency Converter

A Rust CLI tool for checking real-time currency conversion rates powered by the [Frankfurter API](https://frankfurter.dev) (European Central Bank data).

## Build

```bash
cargo build --release
```

The binary will be at `target/release/currency_converter`.

## Usage

### Convert between currencies

```bash
currency_converter convert <AMOUNT> <FROM> <TO>

# Examples
currency_converter convert 100 USD EUR
currency_converter convert 50 gbp jpy
currency_converter convert 1000 eur inr
```

### View exchange rates

```bash
currency_converter rates [BASE] [-t TARGETS]

# Show all rates against USD (default)
currency_converter rates

# Show all rates against EUR
currency_converter rates EUR

# Show specific rates only
currency_converter rates USD -t EUR,GBP,JPY
```

### List supported currencies

```bash
currency_converter currencies
```

## Supported Currencies

30 currencies including USD, EUR, GBP, JPY, CNY, INR, AUD, CAD, CHF, and more. Run `currency_converter currencies` for the full list.

## Data Source

Exchange rates are provided by the [European Central Bank](https://www.ecb.europa.eu/stats/policy_and_exchange_rates/euro_reference_exchange_rates/html/index.en.html) via the Frankfurter API. Rates are updated daily around 16:00 CET on working days. No API key required.
