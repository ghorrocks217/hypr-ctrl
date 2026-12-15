use gtk::prelude::*;
use gtk::{
    Application, ApplicationWindow, Box as GtkBox, Button, Label, Orientation, Scale, Stack, Switch,
};

use crate::{backend, config::Config};

const APP_ID: &str = "io.github.ghorrocks217.HyprCtrl";

pub fn run(config: Config) {
    let app = Application::builder().application_id(APP_ID).build();
    app.connect_activate(move |app| build_window(app, config.clone()));
    app.run();
}

fn build_window(app: &Application, config: Config) {
    install_css();

    let window = ApplicationWindow::builder()
        .application(app)
        .title("Hypr-CTRL")
        .default_width(1050)
        .default_height(700)
        .resizable(true)
        .build();

    let root = GtkBox::new(Orientation::Horizontal, 0);
    root.add_css_class("app-shell");

    let sidebar = GtkBox::new(Orientation::Vertical, 10);
    sidebar.set_width_request(220);
    sidebar.add_css_class("sidebar");

    let brand = Label::new(Some("HYPR-CTRL"));
    brand.add_css_class("brand");
    sidebar.append(&brand);

    let subtitle = Label::new(Some("SYSTEM CONTROL"));
    subtitle.add_css_class("eyebrow");
    subtitle.set_xalign(0.0);
    sidebar.append(&subtitle);

    let stack = Stack::new();
    stack.set_hexpand(true);
    stack.set_vexpand(true);
    stack.set_transition_type(gtk::StackTransitionType::Crossfade);

    let pages = [
        ("overview", "Overview"),
        ("controls", "Quick controls"),
        ("media", "Media"),
        ("system", "System"),
    ];

    for (name, title) in pages {
        let button = Button::with_label(title);
        button.add_css_class("nav-button");
        let stack_clone = stack.clone();
        button.connect_clicked(move |_| stack_clone.set_visible_child_name(name));
        sidebar.append(&button);
    }

    let spacer = GtkBox::new(Orientation::Vertical, 0);
    spacer.set_vexpand(true);
    sidebar.append(&spacer);

    let version = Label::new(Some("Hypr-CTRL 0.1.0"));
    version.add_css_class("muted");
    sidebar.append(&version);

    stack.add_named(&overview_page(), Some("overview"));
    stack.add_named(&controls_page(&config), Some("controls"));
    stack.add_named(&media_page(), Some("media"));
    stack.add_named(&system_page(), Some("system"));

    root.append(&sidebar);
    root.append(&stack);
    window.set_child(Some(&root));
    window.present();
}

fn overview_page() -> GtkBox {
    let page = page_container();
    page.append(&heading("Good evening.", "Your desktop, under control."));

    let card = panel();
    card.append(&section_title("System snapshot"));
    let stats = Label::new(Some(&backend::system_summary()));
    stats.set_xalign(0.0);
    stats.add_css_class("stats");
    card.append(&stats);
    page.append(&card);

    let stats_clone = stats.clone();
    gtk::glib::timeout_add_seconds_local(3, move || {
        stats_clone.set_text(&backend::system_summary());
        gtk::glib::ControlFlow::Continue
    });

    let hint = Label::new(Some(
        "Use the sidebar to manage devices, media, and power settings.",
    ));
    hint.set_xalign(0.0);
    hint.add_css_class("muted");
    page.append(&hint);
    page
}

fn controls_page(config: &Config) -> GtkBox {
    let page = page_container();
    page.append(&heading(
        "Quick controls",
        "Adjust the parts of your system you use every day.",
    ));

    if config.features.audio {
        let card = panel();
        card.append(&section_title("Audio"));
        card.append(&Label::new(Some("Output volume")));
        let volume = Scale::with_range(Orientation::Horizontal, 0.0, 100.0, 1.0);
        volume.set_value(50.0);
        volume.set_hexpand(true);
        volume.connect_value_changed(|scale| {
            let value = scale.value().round() as u32;
            let _ = backend::set_volume(value);
        });
        card.append(&volume);
        page.append(&card);
    }

    if config.features.brightness {
        let card = panel();
        card.append(&section_title("Display"));
        card.append(&Label::new(Some("Brightness")));
        let brightness = Scale::with_range(Orientation::Horizontal, 0.0, 100.0, 1.0);
        brightness.set_value(70.0);
        brightness.set_hexpand(true);
        brightness.connect_value_changed(|scale| {
            let value = scale.value().round() as u32;
            let _ = backend::set_brightness(value);
        });
        card.append(&brightness);
        page.append(&card);
    }

    let toggles = panel();
    toggles.append(&section_title("Connectivity and desktop"));
    if config.features.wifi {
        toggles.append(&toggle_row("Wi-Fi", "wifi", config));
    }
    if config.features.bluetooth {
        toggles.append(&toggle_row("Bluetooth", "bluetooth", config));
    }
    if config.features.dnd {
        toggles.append(&toggle_row("Do Not Disturb", "dnd", config));
    }
    if config.features.night_light {
        toggles.append(&toggle_row("Night light", "night-light", config));
    }
    page.append(&toggles);

    if config.features.power_profile {
        let card = panel();
        card.append(&section_title("Power profile"));
        let row = GtkBox::new(Orientation::Horizontal, 8);
        for (label, profile) in [
            ("Power saver", "power-saver"),
            ("Balanced", "balanced"),
            ("Performance", "performance"),
        ] {
            let button = Button::with_label(label);
            button.add_css_class("secondary-button");
            button.connect_clicked(move |_| {
                if let Err(error) = backend::set_power_profile(profile) {
                    eprintln!("Hypr-CTRL: {error:#}");
                }
            });
            row.append(&button);
        }
        card.append(&row);
        page.append(&card);
    }

    page
}

fn toggle_row(label: &str, feature: &'static str, config: &Config) -> GtkBox {
    let row = GtkBox::new(Orientation::Horizontal, 12);
    row.add_css_class("toggle-row");
    let text = Label::new(Some(label));
    text.set_xalign(0.0);
    text.set_hexpand(true);
    let switch = Switch::new();
    switch.set_active(false);
    let cfg = config.clone();
    switch.connect_state_set(move |_, _| {
        if let Err(error) = backend::toggle(feature, &cfg) {
            eprintln!("Hypr-CTRL: {error:#}");
        }
        gtk::glib::Propagation::Proceed
    });
    row.append(&text);
    row.append(&switch);
    row
}

fn media_page() -> GtkBox {
    let page = page_container();
    page.append(&heading(
        "Media",
        "Control the player currently registered with playerctl.",
    ));
    let card = panel();
    card.append(&section_title("Playback"));
    let row = GtkBox::new(Orientation::Horizontal, 10);
    for (label, action) in [
        ("Previous", "previous"),
        ("Play / Pause", "play-pause"),
        ("Next", "next"),
    ] {
        let button = Button::with_label(label);
        button.add_css_class("secondary-button");
        button.connect_clicked(move |_| {
            if let Err(error) = backend::media(action) {
                eprintln!("Hypr-CTRL: {error:#}");
            }
        });
        row.append(&button);
    }
    card.append(&row);
    page.append(&card);
    page
}

fn system_page() -> GtkBox {
    let page = page_container();
    page.append(&heading("System", "Session and power actions."));
    let card = panel();
    card.append(&section_title("Power"));
    let row = GtkBox::new(Orientation::Horizontal, 10);
    for (label, action) in [
        ("Lock", "lock"),
        ("Log out", "logout"),
        ("Suspend", "suspend"),
        ("Reboot", "reboot"),
        ("Shut down", "shutdown"),
    ] {
        let button = Button::with_label(label);
        button.add_css_class("secondary-button");
        button.connect_clicked(move |_| {
            if let Err(error) = backend::power(action) {
                eprintln!("Hypr-CTRL: {error:#}");
            }
        });
        row.append(&button);
    }
    card.append(&row);
    page.append(&card);
    page
}

fn page_container() -> GtkBox {
    let page = GtkBox::new(Orientation::Vertical, 18);
    page.set_margin_top(34);
    page.set_margin_bottom(34);
    page.set_margin_start(38);
    page.set_margin_end(38);
    page.set_hexpand(true);
    page.set_vexpand(true);
    page.add_css_class("page");
    page
}

fn panel() -> GtkBox {
    let card = GtkBox::new(Orientation::Vertical, 14);
    card.set_margin_bottom(4);
    card.set_margin_top(4);
    card.set_margin_start(2);
    card.set_margin_end(2);
    card.set_hexpand(true);
    card.add_css_class("panel");
    card
}

fn heading(title: &str, subtitle: &str) -> GtkBox {
    let box_ = GtkBox::new(Orientation::Vertical, 6);
    let title = Label::new(Some(title));
    title.set_xalign(0.0);
    title.add_css_class("page-title");
    let subtitle = Label::new(Some(subtitle));
    subtitle.set_xalign(0.0);
    subtitle.add_css_class("muted");
    box_.append(&title);
    box_.append(&subtitle);
    box_
}

fn section_title(title: &str) -> Label {
    let label = Label::new(Some(title));
    label.set_xalign(0.0);
    label.add_css_class("section-title");
    label
}

fn install_css() {
    let provider = gtk::CssProvider::new();
    provider.load_from_data(include_str!("../assets/style.css"));
    if let Some(display) = gtk::gdk::Display::default() {
        gtk::style_context_add_provider_for_display(
            &display,
            &provider,
            gtk::STYLE_PROVIDER_PRIORITY_APPLICATION,
        );
    }
}
