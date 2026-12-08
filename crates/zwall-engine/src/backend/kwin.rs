use super::{Backend, Pointer, Rect, SurfaceHandles};
use std::process::Command;
use zwall_ipc::Monitor;

pub struct KWin;

impl KWin {
    pub fn connect() -> anyhow::Result<Self> {
        anyhow::ensure!(Command::new("kscreen-doctor").arg("-j").output().is_ok_and(|o| o.status.success()), "kscreen-doctor is needed on Plasma Wayland");
        Ok(Self)
    }
}

const SIDEWAYS: u64 = 2 | 8 | 32 | 128;

pub fn parse_outputs(json: &str) -> anyhow::Result<Vec<Monitor>> {
    let v: serde_json::Value = serde_json::from_str(json)?;
    let mut out = Vec::new();
    for o in v["outputs"].as_array().into_iter().flatten().filter(|o| o["enabled"].as_bool() == Some(true)) {
        let scale = o["scale"].as_f64().unwrap_or(1.0).max(0.1);
        let mode = o["modes"].as_array().into_iter().flatten().find(|m| m["id"] == o["currentModeId"]);
        let size = mode.map(|m| &m["size"]).unwrap_or(&o["size"]);
        let (w, h) = (size["width"].as_f64().unwrap_or(0.0), size["height"].as_f64().unwrap_or(0.0));
        let sideways = mode.is_some() && o["rotation"].as_u64().is_some_and(|r| r & SIDEWAYS != 0);
        let (w, h) = if sideways { (h, w) } else { (w, h) };
        out.push(Monitor {
            name: o["name"].as_str().unwrap_or("?").to_string(),
            x: o["pos"]["x"].as_i64().unwrap_or(0) as i32,
            y: o["pos"]["y"].as_i64().unwrap_or(0) as i32,
            width: (w / scale).round() as u32,
            height: (h / scale).round() as u32,
            scale,
            primary: o["priority"].as_u64() == Some(1),
            wallpaper: None,
            span: None,
        });
    }
    Ok(out)
}

impl Backend for KWin {
    fn name(&self) -> &'static str {
        "kwin"
    }

    fn monitors(&mut self) -> anyhow::Result<Vec<Monitor>> {
        let o = Command::new("kscreen-doctor").arg("-j").output()?;
        parse_outputs(&String::from_utf8_lossy(&o.stdout))
    }

    fn create_surface(&mut self, key: &str, _rect: Rect) -> anyhow::Result<SurfaceHandles> {
        anyhow::bail!("{key}: on Plasma Wayland the wallpaper is drawn by Plasma itself")
    }

    fn destroy_surface(&mut self, _key: &str) {}

    fn pointer(&self) -> Option<Pointer> {
        crate::kwin_bridge::pointer().map(|(x, y)| Pointer { x, y })
    }

    fn idle_ms(&self) -> u64 {
        Command::new("qdbus6")
            .args(["org.freedesktop.ScreenSaver", "/ScreenSaver", "org.freedesktop.ScreenSaver.GetSessionIdleTime"])
            .output()
            .ok()
            .and_then(|o| String::from_utf8_lossy(&o.stdout).trim().parse().ok())
            .unwrap_or(0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scaled_outputs_are_logical() {
        let json = r#"{"outputs":[
            {"name":"eDP-1","enabled":true,"pos":{"x":0,"y":0},"scale":2,"priority":1,"currentModeId":"1","modes":[{"id":"1","size":{"width":2880,"height":1800}}]},
            {"name":"HDMI-A-1","enabled":false,"pos":{"x":0,"y":0},"scale":1,"priority":2,"currentModeId":"1","modes":[]}
        ]}"#;
        let m = parse_outputs(json).unwrap();
        assert_eq!(m.len(), 1);
        assert_eq!((m[0].width, m[0].height, m[0].primary), (1440, 900, true));
    }

    #[test]
    fn rotated_outputs_swap_width_and_height() {
        let json = r#"{"outputs":[
            {"name":"DP-10","enabled":true,"pos":{"x":3440,"y":0},"scale":1,"priority":2,"rotation":8,"currentModeId":"1","modes":[{"id":"1","size":{"width":2560,"height":1440}}]},
            {"name":"DP-2","enabled":true,"pos":{"x":0,"y":0},"scale":2,"priority":3,"rotation":2,"currentModeId":"1","modes":[{"id":"1","size":{"width":2880,"height":1800}}]},
            {"name":"DP-3","enabled":true,"pos":{"x":0,"y":0},"scale":1,"priority":4,"rotation":4,"currentModeId":"1","modes":[{"id":"1","size":{"width":1920,"height":1080}}]},
            {"name":"DP-4","enabled":true,"pos":{"x":0,"y":0},"scale":1,"priority":5,"rotation":128,"currentModeId":"1","modes":[{"id":"1","size":{"width":1920,"height":1080}}]},
            {"name":"DP-5","enabled":true,"pos":{"x":0,"y":0},"scale":1,"priority":6,"rotation":8,"size":{"width":1080,"height":1920},"modes":[]},
            {"name":"DP-1","enabled":true,"pos":{"x":0,"y":652},"scale":1,"priority":1,"rotation":1,"currentModeId":"1","modes":[{"id":"1","size":{"width":3440,"height":1440}}]}
        ]}"#;
        let m = parse_outputs(json).unwrap();
        let size = |n: &str| m.iter().find(|o| o.name == n).map(|o| (o.width, o.height)).unwrap();
        assert_eq!(size("DP-10"), (1440, 2560));
        assert_eq!(size("DP-2"), (900, 1440));
        assert_eq!(size("DP-3"), (1920, 1080));
        assert_eq!(size("DP-4"), (1080, 1920));
        assert_eq!(size("DP-5"), (1080, 1920));
        assert_eq!(size("DP-1"), (3440, 1440));
    }
}
