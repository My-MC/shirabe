//! Headless checks of the Japanese and English editor views.
//!
//! The view is drawn into an egui frame at the window's real minimum size, so the tests
//! catch clipped labels, overlapping read-out rows and header controls that no longer fit.
//! Values and the programme timer are compared before and after a language change.

use nih_plug::prelude::*;
use shirabe_plugin::editor::{draw, HistoryView, ScopeView, SettingsUi, SpectrumView};
use shirabe_plugin::params::{LayoutPreset, LoudnessTarget, UiLanguage};
use shirabe_plugin::shared::SharedMeters;
use shirabe_plugin::ShirabeParams;
use shirabe_ui::egui::{self, pos2, vec2, Rect};
use shirabe_ui::i18n::{Lang, Text};
use shirabe_ui::Theme;

struct TestGuiContext;

impl GuiContext for TestGuiContext {
    fn plugin_api(&self) -> PluginApi {
        PluginApi::Vst3
    }
    fn request_resize(&self) -> bool {
        false
    }
    unsafe fn raw_begin_set_parameter(&self, _: ParamPtr) {
        unreachable!()
    }
    unsafe fn raw_set_parameter_normalized(&self, _: ParamPtr, _: f32) {
        unreachable!()
    }
    unsafe fn raw_end_set_parameter(&self, _: ParamPtr) {
        unreachable!()
    }
    fn get_state(&self) -> PluginState {
        unreachable!()
    }
    fn set_state(&self, _: PluginState) {
        unreachable!()
    }
}

struct Frame {
    shapes: Vec<egui::epaint::ClippedShape>,
}

impl Frame {
    fn texts(&self) -> Vec<(&str, Rect, Rect)> {
        self.shapes
            .iter()
            .filter_map(|clipped| match &clipped.shape {
                egui::Shape::Text(text) => Some((
                    text.galley.text(),
                    text.visual_bounding_rect(),
                    clipped.clip_rect,
                )),
                _ => None,
            })
            .collect()
    }

    fn find(&self, label: &str) -> (Rect, Rect) {
        self.texts()
            .into_iter()
            .find(|(text, _, _)| *text == label)
            .map(|(_, bounds, clip)| (bounds, clip))
            .unwrap_or_else(|| panic!("missing {label:?}"))
    }

    fn header(&self) -> Vec<(&str, Rect, Rect)> {
        let mut texts: Vec<_> = self
            .texts()
            .into_iter()
            .filter(|(_, bounds, _)| bounds.top() < 40.0)
            .collect();
        texts.sort_by(|a, b| a.1.left().total_cmp(&b.1.left()));
        texts
    }
}

fn render(
    params: &ShirabeParams,
    shared: &SharedMeters,
    text: Text,
    size: egui::Vec2,
    raw_context: &dyn GuiContext,
) -> Frame {
    renderer(params, shared, text, size, raw_context)(vec![])
}

fn renderer<'a>(
    params: &'a ShirabeParams,
    shared: &'a SharedMeters,
    text: Text,
    size: egui::Vec2,
    raw_context: &'a dyn GuiContext,
) -> impl FnMut(Vec<egui::Event>) -> Frame + 'a {
    let theme = Theme::dark();
    let mut playout = shirabe_plugin::playout::Playout::default();
    let mut scope = ScopeView::new();
    let mut history = HistoryView::new();
    let mut spectrum = SpectrumView::new();
    let mut settings = SettingsUi::default();
    settings.take_preset_request().expect("initial read");
    settings.complete_preset_request(Err(shirabe_plugin::target_presets::Error::Unavailable));
    let ctx = egui::Context::default();
    move |events| {
        let output = ctx.run(
            egui::RawInput {
                screen_rect: Some(Rect::from_min_size(pos2(0.0, 0.0), size)),
                events,
                ..Default::default()
            },
            |ctx| {
                let setter = ParamSetter { raw_context };
                egui::CentralPanel::default().show(ctx, |ui| {
                    draw(
                        ui,
                        params,
                        shared,
                        &theme,
                        &mut playout,
                        &mut scope,
                        &mut history,
                        &mut spectrum,
                        &mut settings,
                        text,
                        true,
                    );
                });
                settings.show(ctx, params, &setter, text, true, true, None);
            },
        );
        Frame {
            shapes: output.shapes,
        }
    }
}

fn set_language(params: &ShirabeParams, language: UiLanguage) {
    unsafe {
        params
            .ui_language
            .as_ptr()
            .set_normalized_value(params.ui_language.preview_normalized(language));
    }
    assert_eq!(params.ui_language.value(), language);
}

fn set_custom_target(params: &ShirabeParams) {
    unsafe {
        params.loudness_target.as_ptr().set_normalized_value(
            params
                .loudness_target
                .preview_normalized(LoudnessTarget::Custom),
        );
    }
    assert_eq!(params.loudness_target.value(), LoudnessTarget::Custom);
}

fn live_meters() -> SharedMeters {
    let shared = SharedMeters::new();
    shared.configure(2, 48_000.0, false);
    shared.stereo.correlation.store(Some(1.0));
    shared.stereo.balance.store(Some(-0.6));
    shared.loudness.integrated.store(Some(-23.0));
    shared.loudness.range.store(Some(0.0));
    shared.loudness.plr.store(Some(16.0));
    shared.loudness.max_momentary.store(Some(-22.0));
    shared.loudness.max_short_term.store(Some(-23.0));
    shared
        .programme_seconds
        .store(83.0, std::sync::atomic::Ordering::Relaxed);
    shared
}

#[test]
fn english_is_the_default_view() {
    let params = ShirabeParams::default();
    let shared = live_meters();
    let frame = render(
        &params,
        &shared,
        Text::new(Lang::English, true),
        vec2(640.0, 380.0),
        &TestGuiContext,
    );
    for label in [
        "Settings",
        "INTEGRATED",
        "PEAK dBFS / TP dBTP",
        "Reset",
        "Pause",
    ] {
        frame.find(label);
    }
}

#[test]
fn japanese_translates_the_editor_labels() {
    let params = ShirabeParams::default();
    set_language(&params, UiLanguage::Japanese);
    let shared = live_meters();
    let frame = render(
        &params,
        &shared,
        Text::new(Lang::Japanese, true),
        vec2(640.0, 380.0),
        &TestGuiContext,
    );
    for label in [
        "設定",
        "統合ラウドネス",
        "ピーク dBFS / TP dBTP",
        "リセット",
        "一時停止",
        "時間",
        "目標",
    ] {
        frame.find(label);
    }
    // The English prose of these controls must be gone, not just accompanied.
    for label in ["Layout", "INTEGRATED", "Test oscillator", "Reset"] {
        assert!(
            frame.texts().iter().all(|(text, _, _)| *text != label),
            "{label:?} is still drawn in Japanese"
        );
    }
}

#[test]
fn both_languages_fit_the_minimum_window() {
    for (language, text) in [
        (UiLanguage::English, Text::new(Lang::English, true)),
        (UiLanguage::Japanese, Text::new(Lang::Japanese, true)),
    ] {
        let params = ShirabeParams::default();
        set_language(&params, language);
        set_custom_target(&params);
        let shared = live_meters();
        // Worst case for the header: the longest rate, correlation and balance labels.
        shared.configure(2, 192_000.0, false);
        let frame = render(&params, &shared, text, vec2(640.0, 380.0), &TestGuiContext);

        for (label, bounds, clip) in frame.texts() {
            assert!(
                clip.contains_rect(bounds),
                "{language:?}: {label:?} is clipped ({bounds:?} outside {clip:?})"
            );
            assert!(
                bounds.right() <= 632.0,
                "{language:?}: {label:?} runs past the right margin"
            );
        }

        let header = frame.header();
        for pair in header.windows(2) {
            assert!(
                pair[0].1.right() <= pair[1].1.left() + 0.5,
                "{language:?}: {:?} overlaps {:?}",
                pair[0].0,
                pair[1].0
            );
        }
        assert!(
            header.iter().any(|(label, _, _)| *label
                == if language == UiLanguage::English {
                    "Settings"
                } else {
                    "設定"
                }),
            "{language:?}: the Settings button is missing"
        );
    }
}

#[test]
fn the_read_out_rows_and_the_lra_note_fit_in_japanese() {
    let params = ShirabeParams::default();
    set_language(&params, UiLanguage::Japanese);
    set_custom_target(&params);
    let shared = live_meters();
    // Still inside the 60 s LRA settling window, so the note is drawn too.
    shared
        .programme_seconds
        .store(30.0, std::sync::atomic::Ordering::Relaxed);
    let frame = render(
        &params,
        &shared,
        Text::new(Lang::Japanese, true),
        vec2(640.0, 380.0),
        &TestGuiContext,
    );

    let (heading, _) = frame.find("統合ラウドネス");
    let theme = Theme::dark();
    let panel = frame
        .shapes
        .iter()
        .find_map(|clipped| match &clipped.shape {
            egui::Shape::Rect(panel)
                if panel.fill == theme.panel && panel.rect.contains_rect(heading) =>
            {
                Some(panel.rect)
            }
            _ => None,
        })
        .expect("read-out panel");
    let mut bottom = heading.bottom();
    for (label, value) in [
        ("LRA", "0.0 LU *"),
        ("PLR", "16.0 LU"),
        ("M 最大", "-22.0 LUFS"),
        ("S 最大", "-23.0 LUFS"),
        ("TP 最大", "-inf dBTP"),
        ("時間", "0:30"),
        ("目標", "-14 / -1"),
    ] {
        let (row, _) = frame.find(label);
        let (value_bounds, _) = frame.find(value);
        assert!(
            row.right() <= value_bounds.left(),
            "{label} overlaps its value"
        );
        let row = row.union(value_bounds);
        assert!(
            panel.contains_rect(row) && row.top() >= bottom,
            "{label} is clipped or overlaps another row"
        );
        bottom = row.bottom();
    }
    let (note, _) = frame.find("＊LRA は 60 秒まで不安定");
    assert!(
        panel.contains_rect(note) && note.top() >= bottom,
        "the Japanese LRA note is clipped or overlaps the rows"
    );
}

#[test]
fn changing_the_language_does_not_touch_the_measurement() {
    let params = ShirabeParams::default();
    let shared = live_meters();
    let english = render(
        &params,
        &shared,
        Text::new(Lang::English, true),
        vec2(820.0, 500.0),
        &TestGuiContext,
    );
    let (english_value, _) = english.find("-23.0");

    set_language(&params, UiLanguage::Japanese);
    let japanese = render(
        &params,
        &shared,
        Text::new(Lang::Japanese, true),
        vec2(820.0, 500.0),
        &TestGuiContext,
    );
    let (japanese_value, _) = japanese.find("-23.0");
    assert_eq!(english_value, japanese_value);

    assert_eq!(shared.loudness.integrated.load(), Some(-23.0));
    assert_eq!(shared.loudness.range.load(), Some(0.0));
    assert_eq!(
        shared
            .programme_seconds
            .load(std::sync::atomic::Ordering::Relaxed),
        83.0
    );
    assert_eq!(params.ui_language.value(), UiLanguage::Japanese);
}

fn click(frame: &mut impl FnMut(Vec<egui::Event>) -> Frame, at: egui::Pos2) -> Frame {
    let _ = frame(vec![egui::Event::PointerMoved(at)]);
    for pressed in [true, false] {
        let _ = frame(vec![egui::Event::PointerButton {
            pos: at,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        }]);
    }
    frame(vec![])
}

#[test]
fn settings_tabs_expose_the_controls_in_both_languages_at_the_minimum() {
    for (lang, settings, sections) in [
        (
            Lang::English,
            "Settings",
            [
                (
                    "Loudness",
                    &[
                        "Custom",
                        "+9 scale",
                        "Absolute",
                        "Reset on play",
                        "±",
                        "TP ≤",
                        "Target presets",
                        "Load",
                        "Refresh",
                        "Save as…",
                        "Preset name",
                        "Note (optional)",
                    ][..],
                ),
                (
                    "Level & scope",
                    &["Level", "Needle", "0 VU =", "L/R", "Trail", "Auto"],
                ),
                (
                    "Test oscillator",
                    &[
                        "Enable test oscillator",
                        "Tone level",
                        "Frequency",
                        "Pass-through, no latency",
                        "-18.0 dBFS",
                        "1.0 kHz",
                    ],
                ),
                ("Display", &["Layout", "Spectrum", "FFT", "Language", "EN"]),
            ],
        ),
        (
            Lang::Japanese,
            "設定",
            [
                (
                    "ラウドネス",
                    &[
                        "カスタム",
                        "+9 目盛り",
                        "絶対値",
                        "再生時にリセット",
                        "±",
                        "TP ≤",
                        "目標値プリセット",
                        "適用",
                        "再読み込み",
                        "新規保存…",
                        "プリセット名",
                        "メモ（任意）",
                    ][..],
                ),
                (
                    "レベルとスコープ",
                    &["レベル", "針", "0 VU =", "L/R", "残光", "自動"],
                ),
                (
                    "テストオシレーター",
                    &[
                        "テストオシレーターを有効にする",
                        "テスト音のレベル",
                        "周波数",
                        "素通し（遅延なし）",
                        "-18.0 dBFS",
                        "1.0 kHz",
                    ],
                ),
                ("表示", &["配置", "スペクトラム", "FFT", "表示言語", "JA"]),
            ],
        ),
    ] {
        let params = ShirabeParams::default();
        set_custom_target(&params);
        unsafe {
            params.layout_preset.as_ptr().set_normalized_value(
                params
                    .layout_preset
                    .preview_normalized(LayoutPreset::Spectrum),
            );
        }
        let shared = live_meters();
        let size = vec2(640.0, 380.0);
        let screen = Rect::from_min_size(egui::Pos2::ZERO, size);
        let mut frame = renderer(
            &params,
            &shared,
            Text::new(lang, true),
            size,
            &TestGuiContext,
        );
        let main = frame(vec![]);
        let mut dialog = click(&mut frame, main.find(settings).0.center());
        let first_tab_pos = dialog.find(sections[0].0).0.center();
        for (section, labels) in sections {
            dialog = click(&mut frame, dialog.find(section).0.center());
            assert_eq!(
                dialog.find(sections[0].0).0.center(),
                first_tab_pos,
                "tab bar moved on {section} ({lang:?})"
            );
            for label in labels {
                // Some labels (e.g. the selected target) are also painted in the readout.
                assert!(
                    dialog.texts().iter().any(|(drawn, bounds, clip)| {
                        drawn == label
                            && clip.contains_rect(*bounds)
                            && screen.contains_rect(*bounds)
                    }),
                    "{lang:?} {section}: missing or clipped label {label:?}"
                );
            }
        }
        let _ = frame(vec![egui::Event::Key {
            key: egui::Key::Escape,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers::NONE,
        }]);
        let main = frame(vec![]);
        assert!(!main
            .texts()
            .iter()
            .any(|(label, _, _)| *label == sections[3].0));
        let dialog = click(&mut frame, main.find(settings).0.center());
        dialog.find(sections[3].1[0]); // Display is still selected after closing.
    }
}

#[test]
fn loading_a_built_in_from_settings_notifies_the_host() {
    #[derive(Default)]
    struct EditContext(std::sync::Mutex<Vec<&'static str>>);
    impl GuiContext for EditContext {
        fn plugin_api(&self) -> PluginApi {
            PluginApi::Vst3
        }
        fn request_resize(&self) -> bool {
            false
        }
        unsafe fn raw_begin_set_parameter(&self, _: ParamPtr) {
            self.0.lock().unwrap().push("begin");
        }
        unsafe fn raw_set_parameter_normalized(&self, param: ParamPtr, normalized: f32) {
            self.0.lock().unwrap().push("set");
            // SAFETY: this pointer belongs to `params` and is used on its UI thread.
            unsafe { param.set_normalized_value(normalized) };
        }
        unsafe fn raw_end_set_parameter(&self, _: ParamPtr) {
            self.0.lock().unwrap().push("end");
        }
        fn get_state(&self) -> PluginState {
            unreachable!()
        }
        fn set_state(&self, _: PluginState) {
            unreachable!()
        }
    }
    let context = EditContext::default();
    let params = ShirabeParams::default();
    let vu_reference = params.vu_reference.value();
    let shared = live_meters();
    let mut render = renderer(
        &params,
        &shared,
        Text::new(Lang::English, true),
        vec2(640.0, 380.0),
        &context,
    );
    let mut frame = render(vec![]);
    for button in ["Settings", "Select a preset", "Spotify", "Load"] {
        frame = click(&mut render, frame.find(button).0.center());
    }
    frame.find("Preset applied");
    // The name is visible in the readout even with the dialog closed.
    let escape = egui::Event::Key {
        key: egui::Key::Escape,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: egui::Modifiers::NONE,
    };
    let frame = render(vec![escape]);
    frame.find("Spotify");
    assert_eq!(params.loudness_target.value(), LoudnessTarget::Streaming14);
    assert_eq!(params.vu_reference.value(), vu_reference);
    assert_eq!(*context.0.lock().unwrap(), ["begin", "set", "end"]);
}

#[test]
fn the_test_tone_indicator_is_visible_only_when_enabled() {
    for (lang, badge) in [
        (Lang::English, "TEST TONE  -18 dBFS  ·  1 kHz"),
        (Lang::Japanese, "テスト音  -18 dBFS  ·  1 kHz"),
    ] {
        let params = ShirabeParams::default();
        let shared = live_meters();
        for enabled in [false, true] {
            unsafe {
                params
                    .osc_enabled
                    .as_ptr()
                    .set_normalized_value(if enabled { 1.0 } else { 0.0 });
            }
            let frame = render(
                &params,
                &shared,
                Text::new(lang, true),
                vec2(640.0, 380.0),
                &TestGuiContext,
            );
            if enabled {
                let (bounds, clip) = frame.find(badge);
                assert!(clip.contains_rect(bounds));
            } else {
                assert!(!frame.texts().iter().any(|(label, _, _)| *label == badge));
            }
        }
    }
}

#[test]
fn the_spectrum_layout_fits_at_the_minimum_size_in_both_languages() {
    for (language, text) in [
        (UiLanguage::English, Text::new(Lang::English, true)),
        (UiLanguage::Japanese, Text::new(Lang::Japanese, true)),
    ] {
        let params = ShirabeParams::default();
        set_language(&params, language);
        // SAFETY: the pointer belongs to `params`, which outlives the frame.
        unsafe {
            params.layout_preset.as_ptr().set_normalized_value(
                params
                    .layout_preset
                    .preview_normalized(LayoutPreset::Spectrum),
            );
        }
        assert_eq!(params.layout_preset.value(), LayoutPreset::Spectrum);
        let shared = live_meters();
        let frame = render(&params, &shared, text, vec2(640.0, 380.0), &TestGuiContext);
        for (label, bounds, clip) in frame.texts() {
            assert!(
                clip.contains_rect(bounds) && bounds.right() <= 632.0,
                "{language:?}: {label:?} {bounds:?} clip {clip:?}"
            );
        }
    }
}
