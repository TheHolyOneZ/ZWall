use serde::{Deserialize, Serialize};
use std::{collections::BTreeMap, path::PathBuf, process::Command};

pub const PLUGIN: &str = "eu.zsync.zwall";

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Original {
    pub plugin: String,

    pub config: BTreeMap<String, String>,
}

const FILES: &[(&str, &[u8])] = include!(concat!(env!("OUT_DIR"), "/plugin_files.rs"));

pub fn available() -> bool {
    let kde = std::env::var("XDG_CURRENT_DESKTOP").unwrap_or_default().split(':').any(|d| d.eq_ignore_ascii_case("kde"));
    kde && script("print('ok')").is_ok_and(|o| o.trim() == "ok")
}

fn script(js: &str) -> anyhow::Result<String> {
    let out = Command::new("qdbus6")
        .args(["org.kde.plasmashell", "/PlasmaShell", "org.kde.PlasmaShell.evaluateScript", js])
        .output()
        .or_else(|_| Command::new("qdbus").args(["org.kde.plasmashell", "/PlasmaShell", "org.kde.PlasmaShell.evaluateScript", js]).output())?;
    anyhow::ensure!(out.status.success(), "plasmashell script failed: {}", String::from_utf8_lossy(&out.stderr).trim());
    Ok(String::from_utf8_lossy(&out.stdout).into_owned())
}

pub fn install() -> anyhow::Result<bool> {
    let base = std::env::var_os("XDG_DATA_HOME").map(PathBuf::from).or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".local/share"))).ok_or_else(|| anyhow::anyhow!("no data dir"))?;
    let dir = base.join("plasma/wallpapers").join(PLUGIN);
    let existed = dir.join("metadata.json").exists();
    let mut changed = false;
    for (rel, bytes) in FILES {
        let path = dir.join(rel);
        if std::fs::read(&path).ok().as_deref() != Some(*bytes) {
            std::fs::create_dir_all(path.parent().unwrap())?;
            std::fs::write(&path, bytes)?;
            changed = true;
        }
    }
    if changed {
        log::info!("plasma: installed wallpaper plugin to {}", dir.display());
    }
    Ok(changed && existed)
}

pub fn in_use() -> bool {
    script(&format!("var n = 0; desktops().forEach(function(d){{ if (d.wallpaperPlugin == '{PLUGIN}') n++; }}); print(n);")).is_ok_and(|o| o.trim().parse::<u32>().is_ok_and(|n| n > 0))
}

pub fn restart_shell() {
    log::info!("plasma: restarting plasmashell so it loads the updated wallpaper plugin");
    let ok = Command::new("systemctl").args(["--user", "try-restart", "plasma-plasmashell.service"]).status().is_ok_and(|s| s.success());
    if !ok {
        log::warn!("plasma: couldn't restart plasmashell; log out and back in to load the updated wallpaper plugin");
        return;
    }
    let started = std::time::Instant::now();
    while started.elapsed() < std::time::Duration::from_secs(20) {
        std::thread::sleep(std::time::Duration::from_millis(500));
        if script("print('ok')").is_ok_and(|o| o.trim() == "ok") {
            return;
        }
    }
    log::warn!("plasma: plasmashell didn't come back within 20 s");
}

fn on_screen(x: i32, y: i32, w: u32, h: u32, body: &str) -> anyhow::Result<String> {
    script(&format!(
        "desktops().forEach(function(d){{ if (d.screen < 0 || d.screen >= screenCount) return; var g = screenGeometry(d.screen); if (g.x=={x} && g.y=={y} && g.width=={w} && g.height=={h}) {{ {body} }} }});"
    ))
}

fn first_original(read: &str) -> Option<Result<Original, serde_json::Error>> {
    serde_json::Deserializer::from_str(read.trim()).into_iter::<Original>().next()
}

pub fn take(x: i32, y: i32, w: u32, h: u32) -> anyhow::Result<Option<Original>> {
    let read = on_screen(
        x,
        y,
        w,
        h,
        "d.currentConfigGroup = ['Wallpaper', d.wallpaperPlugin, 'General']; var c = {}; d.configKeys.forEach(function(k){ c[k] = String(d.readConfig(k)); }); print(JSON.stringify({plugin: d.wallpaperPlugin, config: c}));",
    )?;
    let original = match first_original(&read) {
        Some(Ok(o)) => o,
        Some(Err(e)) => anyhow::bail!("no Plasma desktop at {x},{y} {w}x{h} ({e})"),
        None => anyhow::bail!("no Plasma desktop at {x},{y} {w}x{h}"),
    };
    if original.plugin == PLUGIN {
        return Ok(None);
    }
    on_screen(x, y, w, h, &format!("d.wallpaperPlugin = '{PLUGIN}';"))?;
    log::info!("plasma: screen at {x},{y} now shows ZWall (was {})", original.plugin);
    Ok(Some(original))
}

pub fn give_back(x: i32, y: i32, w: u32, h: u32, original: &Original) -> anyhow::Result<()> {
    let config = serde_json::to_string(&original.config)?;
    let plugin = serde_json::to_string(&original.plugin)?;
    on_screen(
        x,
        y,
        w,
        h,

        &format!("if (d.wallpaperPlugin == '{PLUGIN}') {{ d.wallpaperPlugin = {plugin}; d.currentConfigGroup = ['Wallpaper', {plugin}, 'General']; var c = {config}; Object.keys(c).forEach(function(k){{ d.writeConfig(k, c[k]); }}); }}"),
    )?;
    log::info!("plasma: screen at {x},{y} back to {}", original.plugin);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_second_desktop_on_the_same_screen_is_ignored() {
        let one = r#"{"plugin":"org.kde.image","config":{"Image":"file:///usr/share/wallpapers/Next/","SlidePaths":"/usr/share/wallpapers/"}}"#;
        let other = r#"{"plugin":"org.kde.color","config":{}}"#;
        let read = format!("{one}{other}\n");
        let got = first_original(&read).unwrap().unwrap();
        assert_eq!(got.plugin, "org.kde.image");
        assert_eq!(got.config["Image"], "file:///usr/share/wallpapers/Next/");
        assert!(first_original("\n").is_none());
        assert!(first_original("not json").unwrap().is_err());
    }
}
