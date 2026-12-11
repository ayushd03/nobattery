use std::fs;
use std::io;
use std::path::PathBuf;

#[cfg(target_os = "macos")]
const LABEL: &str = "com.nobattery.app";

pub fn is_enabled() -> bool {
    matches!(autostart_path(), Ok(Some(path)) if path.exists())
}

pub fn set_enabled(enabled: bool) -> io::Result<()> {
    if enabled {
        enable()
    } else {
        disable()
    }
}

fn enable() -> io::Result<()> {
    let exe = std::env::current_exe()?;
    let path = autostart_path()?
        .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "no autostart location"))?;
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir)?;
    }
    fs::write(&path, autostart_body(&exe))?;
    Ok(())
}

fn disable() -> io::Result<()> {
    if let Some(path) = autostart_path()? {
        if path.exists() {
            fs::remove_file(path)?;
        }
    }
    Ok(())
}

fn autostart_path() -> io::Result<Option<PathBuf>> {
    #[cfg(target_os = "macos")]
    {
        let home = dirs::home_dir()
            .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "home directory missing"))?;
        Ok(Some(
            home.join("Library/LaunchAgents")
                .join(format!("{LABEL}.plist")),
        ))
    }
    #[cfg(target_os = "windows")]
    {
        let roaming = dirs::config_dir()
            .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "AppData missing"))?;
        Ok(Some(roaming.join(
            "Microsoft/Windows/Start Menu/Programs/Startup/NoBattery.cmd",
        )))
    }
    #[cfg(target_os = "linux")]
    {
        let config = dirs::config_dir()
            .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "config dir missing"))?;
        Ok(Some(config.join("autostart/nobattery.desktop")))
    }
    #[cfg(not(any(target_os = "macos", target_os = "windows", target_os = "linux")))]
    {
        Ok(None)
    }
}

fn autostart_body(exe: &std::path::Path) -> String {
    let exe = exe.display();
    #[cfg(target_os = "macos")]
    {
        format!(
            r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>Label</key>
    <string>{LABEL}</string>
    <key>ProgramArguments</key>
    <array>
        <string>{exe}</string>
    </array>
    <key>RunAtLoad</key>
    <true/>
    <key>KeepAlive</key>
    <false/>
</dict>
</plist>
"#
        )
    }
    #[cfg(target_os = "windows")]
    {
        format!("@echo off\r\nstart \"\" \"{exe}\"\r\n")
    }
    #[cfg(target_os = "linux")]
    {
        format!(
            "[Desktop Entry]\nType=Application\nName=NoBattery\nExec={exe}\nHidden=false\nX-GNOME-Autostart-enabled=true\n"
        )
    }
    #[cfg(not(any(target_os = "macos", target_os = "windows", target_os = "linux")))]
    {
        String::new()
    }
}
