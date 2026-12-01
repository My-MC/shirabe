//! Colours and zones. Kept as plain data so themes can later be loaded from files.

use crate::egui::{epaint::Shadow, style::WidgetVisuals, Color32, Stroke, Visuals};

/// WCAG 2.2 contrast between two opaque sRGB colours, from 1:1 to 21:1.
pub fn contrast_ratio(fg: Color32, bg: Color32) -> f64 {
    debug_assert!(
        fg.is_opaque() && bg.is_opaque(),
        "composite translucent colours first"
    );
    fn luminance(color: Color32) -> f64 {
        let [r, g, b, _] = color.to_array().map(|s| {
            let s = f64::from(s) / 255.0;
            if s <= 0.04045 {
                s / 12.92
            } else {
                ((s + 0.055) / 1.055).powf(2.4)
            }
        });
        0.2126 * r + 0.7152 * g + 0.0722 * b
    }
    let (a, b) = (luminance(fg), luminance(bg));
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}

/// A colour zone on a meter: applies from `from_db` upwards until the next zone.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Zone {
    /// Lower edge of the zone in dB.
    pub from_db: f32,
    /// Lit segment colour.
    pub lit: Color32,
    /// Unlit segment colour.
    pub unlit: Color32,
}

/// Visual theme shared by all meter widgets.
#[derive(Clone, Debug, PartialEq)]
pub struct Theme {
    /// Window background.
    pub background: Color32,
    /// Background of a meter panel.
    pub panel: Color32,
    /// Primary text.
    pub text: Color32,
    /// Secondary text and tick labels.
    pub text_dim: Color32,
    /// Peak-hold marker.
    pub hold: Color32,
    /// Colour zones for peak meters (dBFS), sorted by ascending `from_db`.
    pub zones: Vec<Zone>,
    /// Colour zones for VU meters (VU), sorted by ascending `from_db`.
    pub vu_zones: Vec<Zone>,
    /// Accent for values within the loudness target tolerance.
    pub on_target: Color32,
    /// Accent for values above the loudness target or true-peak ceiling.
    pub over: Color32,
    /// Height of one bar segment in points (0 draws a continuous bar).
    pub segment_height: f32,
    /// Gap between segments in points.
    pub segment_gap: f32,
}

impl Theme {
    /// Dark theme with segmented bars: green below -9 dBFS, amber to -3 dBFS, red above.
    pub fn dark() -> Self {
        Self {
            background: Color32::from_rgb(0x12, 0x14, 0x17),
            panel: Color32::from_rgb(0x1b, 0x1e, 0x22),
            text: Color32::from_rgb(0xe6, 0xe8, 0xeb),
            text_dim: Color32::from_rgb(0xa2, 0xa9, 0xb1),
            hold: Color32::from_rgb(0xff, 0xff, 0xff),
            zones: vec![
                Zone {
                    from_db: f32::NEG_INFINITY,
                    lit: Color32::from_rgb(0x3d, 0xd6, 0x6b),
                    unlit: Color32::from_rgb(0x16, 0x2e, 0x1f),
                },
                Zone {
                    from_db: -9.0,
                    lit: Color32::from_rgb(0xf2, 0xc1, 0x2e),
                    unlit: Color32::from_rgb(0x33, 0x2b, 0x12),
                },
                Zone {
                    from_db: -3.0,
                    lit: Color32::from_rgb(0xf0, 0x4a, 0x3c),
                    unlit: Color32::from_rgb(0x36, 0x16, 0x14),
                },
            ],
            vu_zones: vec![
                Zone {
                    from_db: f32::NEG_INFINITY,
                    lit: Color32::from_rgb(0xe8, 0xd8, 0xa8),
                    unlit: Color32::from_rgb(0x2e, 0x2a, 0x20),
                },
                Zone {
                    from_db: 0.0,
                    lit: Color32::from_rgb(0xf0, 0x4a, 0x3c),
                    unlit: Color32::from_rgb(0x36, 0x16, 0x14),
                },
            ],
            on_target: Color32::from_rgb(0x3d, 0xd6, 0x6b),
            over: Color32::from_rgb(0xff, 0x72, 0x65),
            segment_height: 3.0,
            segment_gap: 1.0,
        }
    }

    /// Shared egui chrome. Presets still provide the meter palette and main background;
    /// controls use a fixed palette so importing one doesn't recolour the settings dialog.
    pub fn visuals(&self) -> Visuals {
        let mut v = Visuals::dark();
        let text = Color32::from_rgb(0xe6, 0xe8, 0xeb);
        let dialog = Color32::from_rgb(0x25, 0x2c, 0x34);
        let border = Color32::from_rgb(0x9c, 0xac, 0xbc);
        let focus = Color32::from_rgb(0xa9, 0xd9, 0xff);
        let state = |mut w: WidgetVisuals, fill, outline, width: f32| {
            w.bg_fill = fill;
            w.weak_bg_fill = fill;
            w.bg_stroke = Stroke::new(width, outline);
            w.fg_stroke.color = text;
            w
        };
        let w = &mut v.widgets;
        w.noninteractive = state(w.noninteractive, dialog, border, 1.0);
        // In egui 0.31 this also sets the tint target for weak/hint and disabled text.
        w.noninteractive.weak_bg_fill = Color32::from_rgb(0x56, 0x61, 0x6c);
        w.inactive = state(w.inactive, Color32::from_rgb(0x2b, 0x35, 0x40), border, 1.0);
        w.hovered = state(
            w.hovered,
            Color32::from_rgb(0x38, 0x46, 0x55),
            Color32::from_rgb(0xb5, 0xc5, 0xd5),
            1.0,
        );
        w.active = state(w.active, Color32::from_rgb(0x34, 0x4a, 0x61), focus, 2.0);
        w.open = state(w.open, Color32::from_rgb(0x2d, 0x3a, 0x49), focus, 1.0);
        v.selection.bg_fill = Color32::from_rgb(0x35, 0x5c, 0x81);
        v.selection.stroke = Stroke::new(2.0_f32, focus);
        v.extreme_bg_color = Color32::from_rgb(0x13, 0x19, 0x20);
        v.code_bg_color = w.inactive.bg_fill;
        v.faint_bg_color = Color32::from_additive_luminance(0);
        v.hyperlink_color = focus;
        v.warn_fg_color = Color32::from_rgb(0xff, 0xc7, 0x69);
        v.error_fg_color = Color32::from_rgb(0xff, 0x9a, 0x90);
        v.text_cursor.stroke = Stroke::new(2.0_f32, focus);
        v.panel_fill = self.background;
        v.window_fill = dialog;
        v.window_stroke = Stroke::new(2.0_f32, border);
        v.window_shadow = Shadow {
            offset: [0, 8],
            blur: 18,
            spread: 2,
            color: Color32::from_black_alpha(190),
        };
        v.popup_shadow = v.window_shadow;
        v
    }

    /// Subdued but meaningful grid lines on the graph and scope backs.
    pub(crate) fn grid_colour(&self, background: Color32) -> Color32 {
        let mix = |fg: u8, bg: u8| ((u16::from(fg) * 3 + u16::from(bg)) / 4) as u8;
        Color32::from_rgb(
            mix(self.text_dim.r(), background.r()),
            mix(self.text_dim.g(), background.g()),
            mix(self.text_dim.b(), background.b()),
        )
    }

    /// The host parameter slider paints its track outline using `active.bg_fill`.
    /// Scope these overrides to that widget rather than changing the active button fill.
    pub fn style_parameter_slider(v: &mut Visuals) {
        v.selection.bg_fill = Color32::from_rgb(0x42, 0x75, 0x96);
        v.widgets.inactive.bg_fill = v.extreme_bg_color;
        v.widgets.active.bg_fill = Color32::from_rgb(0xea, 0xf5, 0xff);
    }

    /// The peak-meter zone that applies at `db`.
    pub fn zone_at(&self, db: f32) -> &Zone {
        zone_at(&self.zones, db)
    }
}

/// The zone of `zones` (sorted by ascending `from_db`) that applies at `db`.
pub fn zone_at(zones: &[Zone], db: f32) -> &Zone {
    zones
        .iter()
        .rev()
        .find(|z| db >= z.from_db)
        .unwrap_or(&zones[0])
}

impl Default for Theme {
    fn default() -> Self {
        Self::dark()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_contrast_meets_thresholds() {
        let t = Theme::dark();
        let v = t.visuals();
        let mut failures = Vec::new();
        let mut check = |name: &str, fg: Color32, bg, min| {
            let ratio = if fg.is_opaque() {
                contrast_ratio(fg, bg)
            } else {
                1.0
            };
            eprintln!("{name}: {ratio:.2}");
            if ratio < min {
                failures.push(format!("{name}: {ratio:.2} < {min}"));
            }
        };
        for (fg, name) in [
            (t.text, "readout"),
            (t.text_dim, "scale/axis/secondary"),
            (t.on_target, "on-target LUFS"),
            (t.over, "over LUFS"),
        ] {
            check(name, fg, t.background, 4.5);
            check(name, fg, t.panel, 4.5);
        }
        for (name, w) in [
            ("noninteractive", v.widgets.noninteractive),
            ("inactive", v.widgets.inactive),
            ("hovered", v.widgets.hovered),
            ("active", v.widgets.active),
            ("open", v.widgets.open),
        ] {
            check(&format!("{name} text"), w.fg_stroke.color, w.bg_fill, 4.5);
            check(
                &format!("{name} weak-fill text"),
                w.fg_stroke.color,
                w.weak_bg_fill,
                4.5,
            );
            check(
                &format!("{name} outline vs fill"),
                w.bg_stroke.color,
                w.bg_fill,
                3.0,
            );
            // Noninteractive weak fill is a tint target rather than a painted control surface.
            if name != "noninteractive" {
                check(
                    &format!("{name} outline vs weak fill"),
                    w.bg_stroke.color,
                    w.weak_bg_fill,
                    3.0,
                );
            }
            check(
                &format!("{name} outline vs window"),
                w.bg_stroke.color,
                v.window_fill,
                3.0,
            );
            check(
                &format!("{name} outline vs panel"),
                w.bg_stroke.color,
                v.panel_fill,
                3.0,
            );
        }
        check("window outline", v.window_stroke.color, v.window_fill, 3.0);
        check(
            "text edit hint",
            v.weak_text_color(),
            v.extreme_bg_color,
            4.5,
        );
        check("weak dialog text", v.weak_text_color(), v.window_fill, 4.5);
        check(
            "selected tab text",
            v.widgets.inactive.fg_stroke.color,
            v.selection.bg_fill,
            4.5,
        );
        check(
            "focus/selection outline",
            v.selection.stroke.color,
            v.selection.bg_fill,
            3.0,
        );
        for (name, bg) in [
            ("main panel", v.panel_fill),
            ("dialog / combo popup / tooltip", v.window_fill),
            ("title bar", v.widgets.open.weak_bg_fill),
            ("text edit", v.extreme_bg_color),
        ] {
            check(&format!("{name} plain text"), v.text_color(), bg, 4.5);
            check(
                &format!("{name} hint/dim text"),
                v.weak_text_color(),
                bg,
                4.5,
            );
            check(&format!("{name} status error"), v.error_fg_color, bg, 4.5);
            check(&format!("{name} warning"), v.warn_fg_color, bg, 4.5);
            check(&format!("{name} link"), v.hyperlink_color, bg, 4.5);
            check(
                &format!("{name} focus ring"),
                v.selection.stroke.color,
                bg,
                3.0,
            );
            check(
                &format!("{name} window/tooltip outline"),
                v.window_stroke.color,
                bg,
                3.0,
            );
        }
        for w in [
            v.widgets.inactive,
            v.widgets.hovered,
            v.widgets.active,
            v.widgets.open,
        ] {
            check("checkbox and radio mark", w.fg_stroke.color, w.bg_fill, 3.0);
            check(
                "text edit outline",
                w.bg_stroke.color,
                v.extreme_bg_color,
                3.0,
            );
        }
        check(
            "text selection foreground",
            v.text_color(),
            v.selection.bg_fill,
            4.5,
        );
        check(
            "text cursor",
            v.text_cursor.stroke.color,
            v.extreme_bg_color,
            3.0,
        );
        let w = v.widgets.inactive;
        check(
            "disabled button text",
            v.gray_out(w.fg_stroke.color),
            v.gray_out(w.weak_bg_fill),
            3.0,
        );
        assert_ne!(w.fg_stroke.color, v.gray_out(w.fg_stroke.color));
        let mut slider = v.clone();
        Theme::style_parameter_slider(&mut slider);
        let track = slider.widgets.inactive.bg_fill;
        let fill = slider.selection.bg_fill;
        let outline = slider.widgets.active.bg_fill;
        // The pinned nih-plug widget bumps HSV value and drops saturation when dragged.
        let mut hsv = crate::egui::ecolor::Hsva::from(fill);
        hsv.v = (hsv.v + 0.1).min(1.0);
        hsv.s = (hsv.s - 0.1).max(0.0);
        let dragged = Color32::from(hsv);
        for bg in [track, fill, dragged, v.window_fill] {
            check("parameter slider outline", outline, bg, 3.0);
        }
        for fill in [fill, dragged] {
            check("parameter slider filled position", fill, track, 3.0);
        }
        for (name, bg) in [("panel", t.panel), ("background", t.background)] {
            check(&format!("{name} grid"), t.grid_colour(bg), bg, 3.0);
            check(
                &format!("{name} momentary legend/trace"),
                crate::history::momentary_colour(),
                bg,
                4.5,
            );
            check(&format!("{name} hold"), t.hold, bg, 3.0);
        }
        for zone in t.zones.iter().chain(&t.vu_zones) {
            check("lit bar vs unlit track", zone.lit, zone.unlit, 3.0);
            check("lit bar vs panel", zone.lit, t.panel, 3.0);
        }
        assert!(failures.is_empty(), "{}", failures.join("\n"));
    }

    #[test]
    fn contrast_uses_srgb_luminance_not_average_channels() {
        let ratio = contrast_ratio(Color32::WHITE, Color32::BLACK);
        assert!((ratio - 21.0).abs() < 1e-9);
        assert!((contrast_ratio(Color32::BLACK, Color32::RED) - 5.252).abs() < 1e-9);
        assert!((contrast_ratio(Color32::BLACK, Color32::from_gray(4)) - 1.024_282).abs() < 1e-6);
        assert_eq!(contrast_ratio(Color32::WHITE, Color32::WHITE), 1.0);
    }

    #[test]
    fn zones_are_picked_by_level() {
        let t = Theme::dark();
        assert_eq!(t.zone_at(-40.0).from_db, f32::NEG_INFINITY);
        assert_eq!(t.zone_at(-9.0).from_db, -9.0);
        assert_eq!(t.zone_at(-0.1).from_db, -3.0);
    }
}
