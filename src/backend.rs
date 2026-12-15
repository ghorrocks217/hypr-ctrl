use anyhow::{bail, Context, Result};
use std::process::{Command, Output};

use crate::config::Config;

fn command_output(program: &str, args: &[&str]) -> Result<Output> {
    Command::new(program)
        .args(args)
        .output()
        .with_context(|| format!("Could not run {program}. Is it installed?"))
}

fn run(program: &str, args: &[&str]) -> Result<()> {
    let output = command_output(program, args)?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        bail!("{program} failed: {}", stderr.trim());
    }
    Ok(())
}

fn output_text(program: &str, args: &[&str]) -> Option<String> {
    let output = command_output(program, args).ok()?;
    if !output.status.success() {
        return None;
    }
    Some(String::from_utf8_lossy(&output.stdout).trim().to_string())
}

pub fn set_volume(percent: u32) -> Result<()> {
    run(
        "wpctl",
        &["set-volume", "@DEFAULT_AUDIO_SINK@", &format!("{percent}%")],
    )
}

pub fn set_brightness(percent: u32) -> Result<()> {
    run("brightnessctl", &["set", &format!("{percent}%")])
}

pub fn toggle(feature: &str, config: &Config) -> Result<()> {
    match feature {
        "wifi" => {
            let state = output_text("nmcli", &["radio", "wifi"]).unwrap_or_default();
            if state.eq_ignore_ascii_case("enabled") {
                run("nmcli", &["radio", "wifi", "off"])
            } else {
                run("nmcli", &["radio", "wifi", "on"])
            }
        }
        "bluetooth" => {
            let info = output_text("bluetoothctl", &["show"]).unwrap_or_default();
            if info.contains("Powered: yes") {
                run("bluetoothctl", &["power", "off"])
            } else {
                run("bluetoothctl", &["power", "on"])
            }
        }
        "dnd" => run("swaync-client", &["-d"]),
        "night-light" => {
            let active = output_text("systemctl", &["--user", "is-active", "hyprsunset.service"])
                .unwrap_or_default();
            let command = if active == "active" {
                &config.commands.night_light_stop
            } else {
                &config.commands.night_light_start
            };
            run_shell_command(command)
        }
        other => bail!("Unknown toggle: {other}"),
    }
}

fn run_shell_command(command: &str) -> Result<()> {
    let status = Command::new("sh")
        .arg("-lc")
        .arg(command)
        .status()
        .context("Could not start configured command")?;
    if !status.success() {
        bail!("Command failed: {command}");
    }
    Ok(())
}

pub fn media(action: &str) -> Result<()> {
    let action = match action {
        "play-pause" => "play-pause",
        "next" => "next",
        "previous" => "previous",
        _ => bail!("Unknown media action: {action}"),
    };
    run("playerctl", &[action])
}

pub fn set_power_profile(profile: &str) -> Result<()> {
    if !["power-saver", "balanced", "performance"].contains(&profile) {
        bail!("Unsupported power profile");
    }
    run("powerprofilesctl", &["set", profile])
}

pub fn power(action: &str) -> Result<()> {
    match action {
        "lock" => run("hyprlock", &[]),
        "logout" => run("hyprctl", &["dispatch", "exit"]),
        "suspend" => run("systemctl", &["suspend"]),
        "reboot" => run("systemctl", &["reboot"]),
        "shutdown" => run("systemctl", &["poweroff"]),
        _ => bail!("Unknown power action: {action}"),
    }
}

pub fn system_summary() -> String {
    let load = std::fs::read_to_string("/proc/loadavg")
        .ok()
        .and_then(|s| s.split_whitespace().next().map(str::to_owned))
        .unwrap_or_else(|| "Unavailable".into());

    let memory = std::fs::read_to_string("/proc/meminfo")
        .ok()
        .and_then(|s| {
            let total = s
                .lines()
                .find(|l| l.starts_with("MemTotal:"))?
                .split_whitespace()
                .nth(1)?
                .parse::<u64>()
                .ok()?;
            let available = s
                .lines()
                .find(|l| l.starts_with("MemAvailable:"))?
                .split_whitespace()
                .nth(1)?
                .parse::<u64>()
                .ok()?;
            let used = total.saturating_sub(available);
            Some(format!(
                "{:.1} / {:.1} GiB",
                used as f64 / 1_048_576.0,
                total as f64 / 1_048_576.0
            ))
        })
        .unwrap_or_else(|| "Unavailable".into());

    let gpu = output_text(
        "nvidia-smi",
        &["--query-gpu=utilization.gpu", "--format=csv,noheader"],
    )
    .map(|s| format!("{}% usage", s.trim().trim_end_matches('%')))
    .unwrap_or_else(|| "Not detected".into());

    format!("CPU load: {load}\nMemory: {memory}\nNVIDIA GPU: {gpu}")
}

pub fn status_json() -> String {
    let wifi = output_text("nmcli", &["radio", "wifi"]).unwrap_or_else(|| "unknown".into());
    let bluetooth = output_text("bluetoothctl", &["show"])
        .map(|s| {
            if s.contains("Powered: yes") {
                "on"
            } else {
                "off"
            }
        })
        .unwrap_or("unknown");
    format!(
        "{{\"wifi\":\"{}\",\"bluetooth\":\"{}\"}}",
        wifi.replace('"', ""),
        bluetooth
    )
}
