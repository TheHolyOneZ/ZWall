#[cfg(target_os = "linux")]
#[path = "video_linux.rs"]
mod imp;

#[cfg(windows)]
#[path = "video_windows.rs"]
mod imp;

pub use imp::Video;
#[cfg(windows)]
pub use imp::mpv_exe;

pub fn framing(p: &zwall_ipc::Params) -> [f64; 4] {
    let zoom = p.zoom.clamp(0.0, 2.0) as f64;
    [zoom.min(1.0), zoom.max(1.0).log2(), p.pan_x.clamp(-1.0, 1.0) as f64, p.pan_y.clamp(-1.0, 1.0) as f64]
}

#[cfg(test)]
mod tests {
    use super::framing;
    use zwall_ipc::Params;

    #[test]
    fn size_and_position_map_onto_mpv() {
        let f = |zoom: f32, pan_x: f32, pan_y: f32| framing(&Params { zoom, pan_x, pan_y, ..Params::default() });
        assert_eq!(framing(&Params::default()), [1.0, 0.0, 0.0, 0.0]);
        assert_eq!(f(0.0, 0.0, 0.0), [0.0, 0.0, 0.0, 0.0]);
        assert_eq!(f(0.25, -1.0, 1.0), [0.25, 0.0, -1.0, 1.0]);
        assert_eq!(f(2.0, 0.0, 0.0), [1.0, 1.0, 0.0, 0.0]);
        assert!((f(1.5, 0.0, 0.0)[1] - 1.5f64.log2()).abs() < 1e-9);
        assert_eq!(f(9.0, -4.0, 4.0), [1.0, 1.0, -1.0, 1.0]);
    }
}
