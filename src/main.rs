mod alert;
mod app;
mod autostart;
mod battery;
mod config;
mod icon;
mod tray;
mod trigger;

fn main() {
    let args = app::Args::parse();
    if args.help {
        print_help();
        return;
    }
    if let Err(err) = app::run(args) {
        eprintln!("nobattery: {err}");
        std::process::exit(1);
    }
}

fn print_help() {
    eprintln!(
        "\
NoBattery — flash the screen when the battery drops below a limit

Usage:
  nobattery [options]

Options:
  --fake-battery <0-100>  Inject a static battery percent (skips OS events)
  -h, --help              Show this help
"
    );
}
