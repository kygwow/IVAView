//! Window geometry is stored in physical pixels. Keep its logical size across DPI changes.
use winit::dpi::{PhysicalPosition, PhysicalSize};
use winit::event_loop::ActiveEventLoop;
use winit::window::WindowAttributes;

type Bounds = (i32, i32, u32, u32);

fn fit(monitor: Bounds, dpi: f64, saved: Option<Bounds>, previous: Option<f64>) -> Bounds {
    let (left, top, w, h) = monitor;
    // Leave space for borders, title bar, task bar or dock.
    let px = |n: f64| (n * dpi).round() as u32;
    let max_w = w.saturating_sub(px(32.)).max(1);
    let max_h = h.saturating_sub(px(112.)).max(1);
    let (x, y, width, height) = if let Some((x, y, width, height)) = saved {
        let old = previous.filter(|s| s.is_finite() && *s > 0.).unwrap_or(dpi);
        (x, y, px(width as f64 / old), px(height as f64 / old))
    } else {
        (left, top, px(1184.), px(761.))
    };
    let width = width.max(px(360.)).min(max_w);
    let height = height.max(px(280.)).min(max_h);
    let x = x.clamp(left, left + max_w.saturating_sub(width) as i32);
    let y = y.clamp(top, top + max_h.saturating_sub(height) as i32);
    (x, y, width, height)
}

pub fn initial(
    el: &ActiveEventLoop,
    attr: WindowAttributes,
    prefs: &crate::prefs::Prefs,
) -> WindowAttributes {
    let saved = prefs.geometry.filter(|_| prefs.remember);
    let found = saved.and_then(|(x, y, _, _)| {
        el.available_monitors().find(|m| {
            let p = m.position();
            let sz = m.size();
            (x.wrapping_sub(p.x) as u32) < sz.width && (y.wrapping_sub(p.y) as u32) < sz.height
        })
    });
    let restore = saved.filter(|_| found.is_some());
    let Some(m) = found
        .or_else(|| el.primary_monitor())
        .or_else(|| el.available_monitors().next())
    else {
        return attr;
    };
    let p = m.position();
    let sz = m.size();
    let (x, y, w, h) = fit(
        (p.x, p.y, sz.width, sz.height),
        m.scale_factor(),
        restore,
        prefs.geometry_scale,
    );
    let attr = attr.with_inner_size(PhysicalSize::new(w, h));
    if restore.is_some() {
        attr.with_position(PhysicalPosition::new(x, y))
    } else {
        attr
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn default_window_fits_and_scales() {
        for (w, h, dpi) in [
            (800, 600, 1.),
            (1366, 768, 1.25),
            (1920, 1080, 1.5),
            (2560, 1440, 1.75),
            (3840, 2160, 2.),
            (5120, 2880, 2.5),
            (7680, 4320, 3.),
        ] {
            let (_, _, width, height) = fit((0, 0, w, h), dpi, None, None);
            assert!(width <= w && height + (100. * dpi) as u32 <= h);
            if w >= 3840 {
                assert_eq!(width, (1184. * dpi) as u32);
                assert_eq!(height, (761. * dpi).round() as u32);
            }
        }
    }
    #[test]
    fn restore_across_monitors_and_legacy_preferences() {
        let saved = Some((-1900, 50, 1300, 860));
        assert_eq!(
            fit((-3840, 0, 3840, 2160), 2., saved, Some(1.)),
            (-2664, 50, 2600, 1720)
        );
        assert_eq!(fit((-1920, 0, 1920, 1080), 1., saved, None), saved.unwrap());
        assert_eq!(
            fit((0, 0, 800, 600), 1., Some((790, 590, 2000, 1800)), None),
            (0, 0, 768, 488)
        );
    }
}
