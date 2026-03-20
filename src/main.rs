mod api;

use anyhow::Result;
use clap::{Parser, Subcommand};
use colored::Colorize;

#[derive(Parser)]
#[command(name = "currency-converter")]
#[command(about = "Real-time currency conversion rates from the European Central Bank")]
#[command(version)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Convert an amount from one currency to another
    Convert {
        /// Amount to convert
        amount: f64,
        /// Source currency code (e.g. USD)
        from: String,
        /// Target currency code (e.g. EUR)
        to: String,
    },
    /// Show exchange rates for a base currency
    Rates {
        /// Base currency code (default: USD)
        #[arg(default_value = "USD")]
        base: String,
        /// Filter by specific target currencies (comma-separated)
        #[arg(short, long, value_delimiter = ',')]
        targets: Option<Vec<String>>,
    },
    /// List all supported currencies
    Currencies,
}

#[tokio::main]
async fn main() -> Result<()> {
    let cli = Cli::parse();

    match cli.command {
        Commands::Convert { amount, from, to } => {
            convert(amount, &from.to_uppercase(), &to.to_uppercase()).await?;
        }
        Commands::Rates { base, targets } => {
            show_rates(&base.to_uppercase(), targets.as_deref()).await?;
        }
        Commands::Currencies => {
            list_currencies().await?;
        }
    }

    Ok(())
}

async fn convert(amount: f64, from: &str, to: &str) -> Result<()> {
    let targets = vec![to.to_string()];
    let rates = api::fetch_rates(from, Some(&targets)).await?;

    let rate = rates
        .rates
        .get(to)
        .ok_or_else(|| anyhow::anyhow!("Currency '{to}' not found. Run `currencies` to see supported codes."))?;

    let converted = amount * rate;

    println!();
    println!("  {} {}", "Exchange Rate".bold(), format!("({})", rates.date).dimmed());
    println!("  {}", "─".repeat(40).dimmed());
    println!(
        "  {} {} {} = {} {} {}",
        "▸".green(),
        format!("{amount:.2}").bold(),
        from.yellow(),
        format!("{converted:.2}").bold(),
        to.yellow(),
        format!("(1 {from} = {rate:.6} {to})").dimmed(),
    );
    println!();

    Ok(())
}

async fn show_rates(base: &str, targets: Option<&[String]>) -> Result<()> {
    let targets_upper: Option<Vec<String>> = targets.map(|t| t.iter().map(|s| s.to_uppercase()).collect());
    let rates = api::fetch_rates(base, targets_upper.as_deref()).await?;

    println!();
    println!(
        "  {} {} (base: {})",
        "Exchange Rates".bold(),
        format!("({})", rates.date).dimmed(),
        base.yellow()
    );
    println!("  {}", "─".repeat(50).dimmed());

    for (currency, rate) in &rates.rates {
        let bar_len = (rate.log10() * 10.0).abs().round() as usize;
        let bar = "█".repeat(bar_len.min(30));
        println!(
            "  {} {:>10.6}  {}",
            currency.cyan().bold(),
            rate,
            bar.green()
        );
    }

    println!();
    println!(
        "  {} {} currencies shown",
        "Total:".dimmed(),
        rates.rates.len().to_string().bold()
    );
    println!();

    Ok(())
}

async fn list_currencies() -> Result<()> {
    let currencies = api::fetch_currencies().await?;

    println!();
    println!("  {}", "Supported Currencies".bold());
    println!("  {}", "─".repeat(50).dimmed());

    for (code, name) in &currencies {
        println!("  {}  {}", code.cyan().bold(), name);
    }

    println!();
    println!(
        "  {} {} currencies available",
        "Total:".dimmed(),
        currencies.len().to_string().bold()
    );
    println!();

    Ok(())
}
