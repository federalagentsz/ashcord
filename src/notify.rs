//! Desktop notifications (D-Bus on Linux, toasts on Windows, Notification Center on macOS).

pub fn desktop(title: &str, body: &str) {
    tracing::info!("notify: {title}: {body}");
    if std::env::var_os("ASHCORD_NO_NOTIFY").is_some() {
        return;
    }
    let (title, body) = (title.to_string(), body.to_string());
    std::thread::spawn(move || {
        if let Err(e) = notify_rust::Notification::new()
            .appname("Ashcord")
            .summary(&title)
            .body(&body)
            .show()
        {
            tracing::warn!("notification failed: {e}");
        }
    });
}

/// Say something out loud with the system's own voice, one line after another. `text` must not start
/// with a dash (it would be read as an option).
pub fn speak(text: &str) {
    use std::sync::{LazyLock, mpsc};
    static LINES: LazyLock<mpsc::Sender<String>> = LazyLock::new(|| {
        let (tx, rx) = mpsc::channel::<String>();
        std::thread::spawn(move || {
            for line in rx {
                if let Err(e) = say(&line) {
                    tracing::warn!("speaking failed: {e}");
                }
            }
        });
        tx
    });
    tracing::info!("speak: {text}");
    let _ = LINES.send(text.to_string());
}

#[cfg(windows)]
fn say(line: &str) -> std::io::Result<()> {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    // The text goes through the environment, so nothing in it can be read as PowerShell.
    std::process::Command::new("powershell")
        .args(["-NoProfile", "-NonInteractive", "-Command"])
        .arg("Add-Type -AssemblyName System.Speech; (New-Object System.Speech.Synthesis.SpeechSynthesizer).Speak($env:ASHCORD_SAY)")
        .env("ASHCORD_SAY", line)
        .creation_flags(CREATE_NO_WINDOW)
        .status()
        .map(|_| ())
}

#[cfg(not(windows))]
fn say(line: &str) -> std::io::Result<()> {
    let tools: &[&[&str]] = if cfg!(target_os = "macos") {
        &[&["say"]]
    } else {
        &[&["spd-say", "--wait"], &["espeak-ng"], &["espeak"]]
    };
    let mut last = Ok(());
    for t in tools {
        match std::process::Command::new(t[0])
            .args(&t[1..])
            .arg(line)
            .status()
        {
            Ok(_) => return Ok(()),
            Err(e) => last = Err(e),
        }
    }
    last
}
