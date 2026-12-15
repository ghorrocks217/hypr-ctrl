mod backend;
mod config;
mod ui;

use anyhow::Result;

fn main() -> Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let config = config::Config::load()?;

    match args.first().map(String::as_str) {
        Some("status") => {
            println!("{}", backend::status_json());
            Ok(())
        }
        Some("volume") => {
            let value = parse_percent(args.get(1))?;
            backend::set_volume(value)
        }
        Some("brightness") => {
            let value = parse_percent(args.get(1))?;
            backend::set_brightness(value)
        }
        Some("toggle") => {
            let feature = args.get(1).ok_or_else(|| {
                anyhow::anyhow!("Usage: hypr-ctrl toggle <wifi|bluetooth|dnd|night-light>")
            })?;
            backend::toggle(feature, &config)
        }
        Some("power") => {
            let action = args.get(1).ok_or_else(|| {
                anyhow::anyhow!("Usage: hypr-ctrl power <lock|logout|suspend|reboot|shutdown>")
            })?;
            backend::power(action)
        }
        Some("open") | None => {
            ui::run(config);
            Ok(())
        }
        Some(other) => anyhow::bail!("Unknown command: {other}"),
    }
}

fn parse_percent(value: Option<&String>) -> Result<u32> {
    let value: u32 = value
        .ok_or_else(|| anyhow::anyhow!("Missing percentage"))?
        .parse()?;
    if value > 100 {
        anyhow::bail!("Percentage must be between 0 and 100");
    }
    Ok(value)
}
