// What the desktop tells the app: its accent colour (the settings portal, then Plasma's kdeglobals) and whether
// animations are turned off.
use zbus::blocking::Connection;
use zbus::zvariant::{OwnedValue, Value};

fn kdeglobals(section: &str, key: &str) -> Option<String> {
    let home = std::env::var("HOME").ok()?;
    let config = std::env::var("XDG_CONFIG_HOME").ok().filter(|v| !v.is_empty()).unwrap_or(format!("{home}/.config"));
    let text = std::fs::read_to_string(format!("{config}/kdeglobals")).ok()?;
    let mut inside = false;
    for line in text.lines() {
        let line = line.trim();
        if line.starts_with('[') {
            inside = line == section;
        } else if inside {
            if let Some(v) = line.strip_prefix(key).and_then(|r| r.strip_prefix('=')) {
                return Some(v.trim().to_string());
            }
        }
    }
    None
}

/// AccentColor=r,g,b in kdeglobals (Plasma 6), for when the portal cannot be asked.
pub fn kdeglobals_accent() -> Option<u32> {
    let v = kdeglobals("[General]", "AccentColor")?;
    let p: Vec<u32> = v.split(',').filter_map(|x| x.trim().parse().ok()).collect();
    (p.len() >= 3).then(|| 0xFF00_0000 | p[0].min(255) << 16 | p[1].min(255) << 8 | p[2].min(255))
}

/// Plasma's "animation speed" at its lowest (instant) means: no motion, please.
pub fn reduced_motion() -> bool {
    kdeglobals("[KDE]", "AnimationDurationFactor").and_then(|v| v.parse::<f32>().ok()).is_some_and(|f| f <= 0.0)
}

/// Portal value: variant(s) around a struct of three doubles in 0..1; out of range means no accent is set.
fn parse_accent(v: &Value<'_>) -> Option<u32> {
    let mut x = v;
    while let Value::Value(inner) = x {
        x = inner;
    }
    let Value::Structure(st) = x else { return None };
    let f: Vec<f64> = st.fields().iter().filter_map(|f| f64::try_from(f).ok()).collect();
    if f.len() != 3 || f.iter().any(|d| !(0.0..=1.0).contains(d)) {
        return None;
    }
    let b = |d: f64| ((d * 255.0).round() as u32).min(255);
    Some(0xFF00_0000 | b(f[0]) << 16 | b(f[1]) << 8 | b(f[2]))
}

/// Reads the accent once, then follows the portal's SettingChanged signal, on a thread of its own.
pub fn watch_accent(report: impl Fn(Option<u32>) + Send + 'static) {
    std::thread::spawn(move || {
        let Ok(conn) = Connection::session() else {
            report(kdeglobals_accent());
            return;
        };
        let read = conn.call_method(
            Some("org.freedesktop.portal.Desktop"),
            "/org/freedesktop/portal/desktop",
            Some("org.freedesktop.portal.Settings"),
            "Read",
            &("org.freedesktop.appearance", "accent-color"),
        );
        let first = read.ok().and_then(|m| m.body().deserialize::<OwnedValue>().ok().and_then(|v| parse_accent(&v)));
        report(first.or_else(kdeglobals_accent));
        let Ok(proxy) = zbus::blocking::Proxy::new(
            &conn,
            "org.freedesktop.portal.Desktop",
            "/org/freedesktop/portal/desktop",
            "org.freedesktop.portal.Settings",
        ) else {
            return;
        };
        let Ok(signals) = proxy.receive_signal("SettingChanged") else { return };
        for m in signals {
            if let Ok((ns, key, v)) = m.body().deserialize::<(String, String, OwnedValue)>() {
                if ns == "org.freedesktop.appearance" && key == "accent-color" {
                    report(parse_accent(&v).or_else(kdeglobals_accent));
                }
            }
        }
    });
}
