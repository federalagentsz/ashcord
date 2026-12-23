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

type Voice = crate::config::VcNarrator;

/// Say something out loud with one of the system's own voices, one line after another.
pub fn speak(text: &str, voice: &Voice) {
    use std::sync::{LazyLock, mpsc};
    static LINES: LazyLock<mpsc::Sender<(String, Voice)>> = LazyLock::new(|| {
        let (tx, rx) = mpsc::channel::<(String, Voice)>();
        std::thread::spawn(move || {
            for (line, voice) in rx {
                if let Err(e) = say(&line, &voice) {
                    tracing::warn!("speaking failed: {e}");
                }
            }
        });
        tx
    });
    tracing::info!("speak: {text}");
    // A dash at the start would be read as an option.
    let text = text.trim_start_matches(['-', ' ']).to_string();
    let _ = LINES.send((text, voice.clone()));
}

#[cfg(windows)]
fn say(line: &str, v: &Voice) -> std::io::Result<()> {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    // The text goes through the environment, so nothing in it can be read as PowerShell. Speed is -10 to
    // 10 there, with 10 about 3 times as fast.
    let rate = (v.rate.max(0.1).log(3.0) * 10.0).round().clamp(-10.0, 10.0);
    std::process::Command::new("powershell")
        .args(["-NoProfile", "-NonInteractive", "-Command"])
        .arg("Add-Type -AssemblyName System.Speech; $s = New-Object System.Speech.Synthesis.SpeechSynthesizer; try { if ($env:ASHCORD_VOICE) { $s.SelectVoice($env:ASHCORD_VOICE) } } catch {}; $s.Rate = [int]$env:ASHCORD_RATE; $s.Volume = [int]$env:ASHCORD_VOLUME; $s.Speak($env:ASHCORD_SAY)")
        .env("ASHCORD_SAY", line)
        .env("ASHCORD_VOICE", &v.voice)
        .env("ASHCORD_RATE", rate.to_string())
        .env("ASHCORD_VOLUME", ((v.volume.clamp(0.0, 1.0) * 100.0) as u32).to_string())
        .creation_flags(CREATE_NO_WINDOW)
        .status()
        .map(|_| ())
}

#[cfg(not(windows))]
fn say(line: &str, v: &Voice) -> std::io::Result<()> {
    let tools = tools(v);
    let mut last = Ok(());
    for t in &tools {
        match std::process::Command::new(&t[0])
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

/// The programs to try, with their options. macOS has no option for the volume: it goes in the text,
/// as `say` understands `[[volm 0.5]]`.
#[cfg(not(windows))]
fn tools(v: &Voice) -> Vec<Vec<String>> {
    let (rate, volume) = (v.rate.clamp(0.1, 10.0), v.volume.clamp(0.0, 1.0));
    let named = |option: &str| match v.voice.is_empty() || v.voice.starts_with('-') {
        true => vec![],
        false => vec![option.to_string(), v.voice.clone()],
    };
    let own = |s: &str| s.to_string();
    if cfg!(target_os = "macos") {
        let speed = [own("say"), own("-r"), format!("{:.0}", 175.0 * rate)];
        return vec![[&speed[..], &named("-v"), &[format!("[[volm {volume}]]")]].concat()];
    }
    let percent = (
        (rate.log(3.0) * 100.0).clamp(-100.0, 100.0),
        volume * 200.0 - 100.0,
    );
    let spd = ["spd-say", "--wait", "-r"].map(own);
    let spd = [
        &spd[..],
        &[
            format!("{:.0}", percent.0),
            own("-i"),
            format!("{:.0}", percent.1),
        ],
    ]
    .concat();
    let espeak = [
        own("-s"),
        format!("{:.0}", 175.0 * rate),
        own("-a"),
        format!("{:.0}", 100.0 * volume),
    ];
    vec![
        [spd, named("-y")].concat(),
        [&[own("espeak-ng")], &espeak[..], &named("-v")].concat(),
        [&[own("espeak")], &espeak[..], &named("-v")].concat(),
    ]
}
