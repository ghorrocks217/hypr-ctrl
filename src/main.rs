mod backend;
mod config;
mod ui;

use anyhow::Result;

fn main() -> Result<()> {
    let config = config::Config::load()?;

    let args: Vec<String> = std::env::args().skip(1).collect();

    if args.is_empty() || args[0] == "open" {
        ui::run(config);
        return Ok(());
    }

    match args[0].as_str() {
        "status" => {
            println!("{}", backend::status_json(&config));
        }

        "toggle" => {
            let feature = args
                .get(1)
                .ok_or_else(|| anyhow::anyhow!("Missing feature"))?;

            backend::toggle(feature, &config)?;
        }

        "volume" => {
            let value = parse_value(&args)?;
            backend::set_volume(value)?;
        }

        "brightness" => {
            let value = parse_value(&args)?;
            backend::set_brightness(value)?;
        }

        "power" => {
            let action = args
                .get(1)
                .ok_or_else(|| anyhow::anyhow!("Missing power action"))?;

            backend::power(action)?;
        }

        "media" => {
            let action = args
                .get(1)
                .ok_or_else(|| anyhow::anyhow!("Missing media action"))?;

            backend::media(action)?;
        }

        _ => anyhow::bail!("Unknown command: {}", args[0]),
    }

    Ok(())
}

fn parse_value(args: &[String]) -> Result<u32> {
    let value: u32 = args
        .get(1)
        .ok_or_else(|| anyhow::anyhow!("Missing value"))?
        .parse()?;

    if value > 150 {
        anyhow::bail!("Value must be between 0 and 150");
    }

    Ok(value)
}
