//! Shirabe Meter Suite standalone application.
//!
//! Measures an audio input device, what the computer plays, or a local WAV / FLAC file
//! played through an output device, with the same meters and the same view as the plug-in.

// Release builds on Windows should not open a console window next to the GUI.
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod appearance;
mod audio;
mod context;
mod decode;
mod file_io;
mod file_out;
mod measurement;
mod output;
mod player;
#[cfg(target_os = "linux")]
mod pulse;
mod resample;
mod ring;
mod settings;
#[cfg(target_os = "macos")]
mod tap;

use std::path::Path;
use std::sync::Arc;
use std::time::{Duration, Instant, SystemTime};

use eframe::egui;
use nih_plug::prelude::ParamSetter;
use shirabe_plugin::engine::MeterEngine;
use shirabe_plugin::playout::Playout;
use shirabe_plugin::shared::SharedMeters;
use shirabe_plugin::{
    editor::{self, HistoryView, ScopeView, SettingsUi, SpectrumView, StandaloneSettingsPanels},
    fonts, target_presets, ShirabeParams,
};
use shirabe_ui::i18n::Text;
use shirabe_ui::Theme;

use appearance::Appearance;
use audio::{Choice, InputChannels, Source};
use context::StandaloneContext;
use decode::format_time;
use file_io::Worker;
use output::DeviceRef;
use player::Playback;
use settings::{Settings, SettingsWindowGeometry};

/// Result of the last appearance import or export, shown in its window.
struct FileStatus {
    text: String,
    error: bool,
}

impl FileStatus {
    fn ok(text: String) -> Self {
        Self { text, error: false }
    }

    fn error(text: String) -> Self {
        Self { text, error: true }
    }
}

enum FileResult {
    Import(String, Result<Appearance, appearance::Error>),
    Export {
        path: String,
        revision: u64,
        overwrite: bool,
        result: Result<(), appearance::Error>,
    },
    Measurement {
        path: String,
        revision: u64,
        overwrite: bool,
        result: Result<(), file_out::WriteError>,
    },
    Settings(anyhow::Result<()>),
    TargetPresets(Result<target_presets::Response, target_presets::Error>),
}

struct App {
    params: Arc<ShirabeParams>,
    shared: Arc<SharedMeters>,
    context: StandaloneContext,
    theme: Theme,
    /// Whether the installed fonts cover the Japanese catalogue; checked in the first frame,
    /// because egui has no fonts before `Context::run()`.
    japanese: Option<bool>,
    source: Source,
    input_channels: InputChannels,
    running: Option<audio::Running>,
    start_error: Option<String>,
    hosts: Vec<String>,
    host: String,
    inputs: Vec<Choice>,
    playing: Vec<Choice>,
    outputs: Vec<DeviceRef>,
    /// Output device for file playback; `None` uses the default output.
    output: Option<DeviceRef>,
    /// Path typed or dropped for file playback.
    file: String,
    /// Parameter values in the last requested settings snapshot.
    saved_params: std::collections::BTreeMap<String, f32>,
    /// Display-only history of the Lissajous view.
    scope: ScopeView,
    playout: Playout,
    /// Display-only history of the loudness graph.
    history: HistoryView,
    spectrum: SpectrumView,
    settings_ui: SettingsUi,
    settings_window: SettingsWindowGeometry,
    settings_open_geometry: Option<SettingsWindowGeometry>,
    target_preset_job: bool,
    last_check: Instant,
    appearance_target: appearance::Target,
    /// Outcome of the last appearance action.
    appearance_status: Option<FileStatus>,
    /// Whether the measurement export window is open.
    show_measurement: bool,
    measurement_target: file_out::Target,
    measurement_format: measurement::Format,
    measurement_include_path: bool,
    /// Outcome of the last measurement export.
    measurement_status: Option<FileStatus>,
    file_io: std::io::Result<Worker<FileResult>>,
    /// Only the latest settings snapshot needs saving when the worker is busy.
    pending_settings: Option<Settings>,
    import_awaiting_save: Option<String>,
    import_save_warning: Option<String>,
}

impl App {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        Self::from_settings(cc, Settings::load())
    }

    fn from_settings(cc: &eframe::CreationContext<'_>, settings: Settings) -> Self {
        let source = settings
            .source
            .clone()
            .unwrap_or_else(|| audio::default_source().unwrap_or_default());
        let hosts = audio::hosts();
        let host = match &source {
            Source::Input { host, .. } | Source::Output { host, .. } => host.clone(),
            _ => cpal_default_host(&hosts),
        };
        let mut app = Self::with_state(cc, &settings, host);
        app.hosts = hosts;
        app.inputs = audio::inputs(&app.host);
        app.playing = audio::playing(&app.host);
        app.outputs = output::outputs(&app.host);
        app.file = match &source {
            Source::File { path } => path.clone(),
            _ => String::new(),
        };

        // A saved file is not started automatically; the user presses Play.
        if matches!(source, Source::File { .. }) {
            app.source = source;
        } else {
            app.select(source);
        }
        app
    }

    /// Sets up editor state without querying hardware or starting an audio stream.
    fn with_state(cc: &eframe::CreationContext<'_>, settings: &Settings, host: String) -> Self {
        // An imported theme is saved with the settings; unreadable colours fall back to the
        // built-in dark theme instead of refusing to start.
        let theme = settings
            .theme
            .as_ref()
            .and_then(|spec| spec.to_theme().ok())
            .unwrap_or_default();
        // eframe follows the system theme by default (light on many Windows setups); the
        // meters are designed for the dark theme only.
        cc.egui_ctx.set_theme(egui::Theme::Dark);
        apply_visuals(&cc.egui_ctx, &theme);
        fonts::install(&cc.egui_ctx);

        let params = Arc::new(ShirabeParams::default());
        context::load_params(params.as_ref(), &settings.params);
        let repaint = cc.egui_ctx.clone();
        Self {
            params,
            shared: Arc::new(SharedMeters::new()),
            context: StandaloneContext,
            theme,
            japanese: None,
            source: Source::None,
            input_channels: settings.input_channels,
            running: None,
            start_error: None,
            inputs: Vec::new(),
            playing: Vec::new(),
            outputs: Vec::new(),
            output: settings.output.clone(),
            file: String::new(),
            hosts: Vec::new(),
            host,
            saved_params: settings.params.clone(),
            scope: ScopeView::new(),
            playout: Playout::default(),
            history: HistoryView::new(),
            spectrum: SpectrumView::new(),
            settings_ui: SettingsUi::default(),
            settings_window: settings.settings_window,
            settings_open_geometry: None,
            target_preset_job: false,
            last_check: Instant::now(),
            appearance_target: appearance::Target::new(
                settings::default_appearance_path()
                    .map_or_else(String::new, |p| p.display().to_string()),
            ),
            appearance_status: None,
            show_measurement: false,
            measurement_target: file_out::Target::new(
                settings::default_measurement_path(measurement::Format::Csv.extension())
                    .map_or_else(String::new, |p| p.display().to_string()),
            ),
            measurement_format: measurement::Format::Csv,
            measurement_include_path: false,
            measurement_status: None,
            file_io: Worker::new(move || repaint.request_repaint()),
            pending_settings: None,
            import_awaiting_save: None,
            import_save_warning: None,
        }
    }

    /// Switches to `source`; falls back to no input if it cannot be opened.
    fn select(&mut self, source: Source) {
        // Stop the old stream first: some drivers allow only one stream per device.
        self.running = None;
        // An empty file path is valid; prepare idle meters until a file is chosen.
        let audio_source = match &source {
            Source::File { path } if path.trim().is_empty() => &Source::None,
            _ => &source,
        };
        let engine = MeterEngine::new(self.params.clone(), self.shared.clone());
        match audio::start(
            audio_source,
            engine,
            self.output.as_ref(),
            self.input_channels,
        ) {
            Ok(r) => {
                self.running = Some(r);
                self.start_error = None;
                self.source = source;
            }
            Err(e) => {
                self.start_error = Some(format!("{e:#}"));
                // Silence keeps the meters falling instead of freezing at the last value.
                let engine = MeterEngine::new(self.params.clone(), self.shared.clone());
                self.running = audio::start(&Source::None, engine, None, self.input_channels).ok();
                if !matches!(source, Source::File { .. }) {
                    self.source = Source::None;
                } else {
                    // Keep the file mode so that the path can be corrected.
                    self.source = source;
                }
            }
        }
    }

    fn save_settings(&mut self) {
        self.saved_params = context::save_params(self.params.as_ref());
        self.pending_settings = Some(Settings {
            source: Some(self.source.clone()),
            input_channels: self.input_channels,
            params: self.saved_params.clone(),
            output: self.output.clone(),
            theme: (self.theme != Theme::dark())
                .then(|| appearance::ThemeSpec::from_theme(&self.theme)),
            settings_window: self.settings_window,
        });
    }

    /// Saves the settings about once a second when a parameter has changed, so they survive
    /// an abnormal exit.
    fn save_if_changed(&mut self) {
        if self.last_check.elapsed() < Duration::from_secs(1) {
            return;
        }
        self.last_check = Instant::now();
        if context::save_params(self.params.as_ref()) != self.saved_params {
            self.save_settings();
        }
    }

    fn refresh_devices(&mut self) {
        self.inputs = audio::inputs(&self.host);
        self.playing = audio::playing(&self.host);
        self.outputs = output::outputs(&self.host);
        // A device of another audio API cannot be used with this one.
        if self
            .output
            .as_ref()
            .is_some_and(|device| device.host != self.host)
        {
            self.output = None;
        }
    }

    fn playback(&self) -> Option<&Playback> {
        self.running.as_ref().and_then(|r| r.playback.as_ref())
    }

    fn audio_bar(&mut self, ui: &mut egui::Ui, text: Text) {
        let mut new_source = None;
        editor::chrome_spacing(ui);
        // Allocate Reload first, so only the source combo gives up space at narrow widths.
        ui.allocate_ui_with_layout(
            egui::vec2(ui.available_width(), ui.spacing().interact_size.y),
            egui::Layout::right_to_left(egui::Align::Center),
            |ui| {
                if ui
                    .button(text.refresh())
                    .on_hover_text(text.refresh_hint())
                    .clicked()
                {
                    self.hosts = audio::hosts();
                    self.refresh_devices();
                }
                ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                    ui.label(text.audio_api());
                    let previous_host = self.host.clone();
                    egui::ComboBox::from_id_salt("audio-host")
                        .width(100.0)
                        .selected_text(self.host.as_str())
                        .show_ui(ui, |ui| {
                            for h in &self.hosts {
                                ui.selectable_value(&mut self.host, h.clone(), h.as_str());
                            }
                        });
                    if self.host != previous_host {
                        self.refresh_devices();
                    }
                    ui.label(text.source());
                    let current = match &self.source {
                        Source::File { path } => file_label(text, path),
                        _ => self
                            .inputs
                            .iter()
                            .chain(&self.playing)
                            .find(|c| c.source == self.source)
                            .map_or_else(|| text.none().to_owned(), |c| c.label.clone()),
                    };
                    egui::ComboBox::from_id_salt("audio-source")
                        .width(ui.available_width())
                        .truncate()
                        .selected_text(current.as_str())
                        .show_ui(ui, |ui| {
                            if ui
                                .selectable_label(self.source == Source::None, text.none())
                                .clicked()
                            {
                                new_source = Some(Source::None);
                            }
                            let groups = [
                                (text.inputs(), &self.inputs),
                                (text.playing_here(), &self.playing),
                            ];
                            for (title, list) in groups {
                                if list.is_empty() {
                                    continue;
                                }
                                ui.separator();
                                ui.label(
                                    egui::RichText::new(title)
                                        .small()
                                        .color(self.theme.text_dim),
                                );
                                for c in list {
                                    if ui
                                        .selectable_label(c.source == self.source, c.label.as_str())
                                        .clicked()
                                    {
                                        new_source = Some(c.source.clone());
                                    }
                                }
                            }
                            ui.separator();
                            ui.label(
                                egui::RichText::new(text.file_playback())
                                    .small()
                                    .color(self.theme.text_dim),
                            );
                            let selected = matches!(self.source, Source::File { .. });
                            if ui.selectable_label(selected, text.audio_file()).clicked() {
                                new_source = Some(Source::File {
                                    path: self.file.trim().to_owned(),
                                });
                            }
                        })
                        .response
                        .on_hover_text(current.as_str());
                });
            },
        );
        ui.allocate_ui_with_layout(
            egui::vec2(ui.available_width(), ui.spacing().interact_size.y),
            egui::Layout::right_to_left(egui::Align::Center),
            |ui| {
                editor::meter_actions(ui, &self.shared, text, &mut self.settings_ui);
                if ui
                    .button(text.measurement_export())
                    .on_hover_text(text.measurement_export_hint())
                    .clicked()
                {
                    self.show_measurement = !self.show_measurement;
                    self.measurement_target.invalidate();
                }
                // After reserving the action group, align the remaining content at the left.
                ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                    let stream_error = self
                        .running
                        .as_ref()
                        .and_then(|r| r.error.lock().unwrap().clone());
                    if let Some(error) = self
                        .start_error
                        .as_deref()
                        .map(|e| text.cannot_start(e))
                        .or_else(|| stream_error.as_deref().map(|e| text.stream_error(e)))
                    {
                        ui.add(
                            egui::Label::new(egui::RichText::new(&error).color(self.theme.over))
                                .truncate(),
                        )
                        .on_hover_text(error);
                    } else if let Some(r) = &self.running {
                        let label = match (self.input_channels, r.source_format) {
                            (InputChannels::Auto, None) => text.none().into(),
                            (InputChannels::Auto, Some(_)) => r.status.as_str().into(),
                            (mode, Some((rate, channels))) => std::borrow::Cow::Owned(format!(
                                "{:.1} kHz  ·  {channels} ch → {}",
                                rate / 1000.0,
                                mode.label(text)
                            )),
                            (mode, None) => std::borrow::Cow::Owned(format!(
                                "{}  ·  {}",
                                text.none(),
                                mode.label(text)
                            )),
                        };
                        ui.add(
                            egui::Label::new(
                                egui::RichText::new(label.as_ref()).color(self.theme.text_dim),
                            )
                            .truncate(),
                        )
                        .on_hover_ui(|ui| {
                            if let Some(name) = &r.stream_name {
                                ui.label(name);
                            }
                            ui.label(label.as_ref());
                            if !r.status.is_empty() && r.status != label {
                                ui.label(&r.status);
                            }
                        });
                    }
                });
            },
        );
        if let Some(s) = new_source {
            if s != self.source {
                self.select(s);
                self.save_settings();
            }
        }
    }

    /// Output device, file and transport; only shown for file playback.
    fn playback_bar(&mut self, ui: &mut egui::Ui, text: Text) {
        let (paused, ended, position, duration) = match self.playback() {
            Some(p) => (p.paused(), p.ended(), p.position(), p.duration()),
            None => (false, false, 0.0, None),
        };
        let mut new_output: Option<DeviceRef> = None;
        let mut start = false;
        let mut toggle_pause = false;
        ui.allocate_ui_with_layout(
            egui::vec2(ui.available_width(), ui.spacing().interact_size.y),
            egui::Layout::right_to_left(egui::Align::Center),
            |ui| {
                let total = duration.map_or_else(|| "-:--".to_owned(), format_time);
                let mut label = format!("{} / {}", format_time(position), total);
                if ended {
                    label.push_str("  ");
                    label.push_str(text.end());
                }
                ui.label(egui::RichText::new(label).color(self.theme.text_dim));
                if self.playback().is_some() {
                    let pause = if paused {
                        text.resume_playback()
                    } else {
                        text.pause_playback()
                    };
                    if ui
                        .button(text.from_start())
                        .on_hover_text(text.from_start_hint())
                        .clicked()
                    {
                        start = true;
                    }
                    if ui
                        .button(pause)
                        .on_hover_text(text.pause_playback_hint())
                        .clicked()
                    {
                        toggle_pause = true;
                    }
                } else if ui
                    .button(text.play())
                    .on_hover_text(text.play_hint())
                    .clicked()
                {
                    start = true;
                }
                ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                    ui.label(text.output());
                    let current = self.output.as_ref().map_or_else(
                        || text.default_output().to_owned(),
                        |d| d.label().to_owned(),
                    );
                    ui.allocate_ui_with_layout(
                        egui::vec2(160.0, ui.spacing().interact_size.y),
                        egui::Layout::left_to_right(egui::Align::Center),
                        |ui| {
                            egui::ComboBox::from_id_salt("playback-output")
                                .width(ui.available_width())
                                .truncate()
                                .selected_text(current.as_str())
                                .show_ui(ui, |ui| {
                                    for device in &self.outputs {
                                        if ui
                                            .selectable_label(
                                                self.output.as_ref() == Some(device),
                                                device.label(),
                                            )
                                            .clicked()
                                        {
                                            new_output = Some(device.clone());
                                        }
                                    }
                                })
                                .response
                                .on_hover_text(current);
                        },
                    );

                    ui.label(text.file());
                    let mut file = std::mem::take(&mut self.file);
                    let response = ui.add(
                        egui::TextEdit::singleline(&mut file)
                            .desired_width(ui.available_width() - 8.0)
                            .hint_text(text.file_hint()),
                    );
                    self.file = file;
                    if response.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                        start = true;
                    }
                });
            },
        );

        if let Some(device) = new_output {
            if self.output.as_ref() != Some(&device) {
                self.output = Some(device);
                if let Source::File { path } = self.source.clone() {
                    if !path.trim().is_empty() {
                        self.select(Source::File { path });
                    }
                }
                self.save_settings();
            }
        }
        if toggle_pause {
            if let Some(p) = self.playback() {
                p.set_paused(!p.paused());
            }
        }
        if start {
            self.select(Source::File {
                path: self.file.trim().to_owned(),
            });
            self.save_settings();
        }
    }

    /// Appearance tab: a file path and the two explicit actions.
    fn appearance_contents(&mut self, ui: &mut egui::Ui, text: Text) {
        ui.strong(text.appearance_title());
        ui.label(
            egui::RichText::new(text.appearance_note())
                .small()
                .color(ui.visuals().weak_text_color()),
        );
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            ui.label(text.file());
            let mut path = self.appearance_target.path().to_owned();
            if ui
                .add(
                    egui::TextEdit::singleline(&mut path)
                        .desired_width(310.0)
                        .hint_text(text.appearance_path_hint()),
                )
                .changed()
            {
                self.appearance_target.set_path(path);
            }
        });
        ui.horizontal(|ui| {
            let enabled = !self.file_io_busy() && self.import_awaiting_save.is_none();
            if ui
                .add_enabled(enabled, egui::Button::new(text.import()))
                .on_hover_text(text.import_hint())
                .clicked()
            {
                self.import_appearance(text);
            }
            if ui
                .add_enabled(enabled, egui::Button::new(text.export()))
                .on_hover_text(text.export_hint())
                .clicked()
            {
                self.export_appearance(false, text);
            }
            if self.appearance_target.pending().is_some() {
                if ui
                    .add_enabled(enabled, egui::Button::new(text.overwrite()))
                    .on_hover_text(text.overwrite_hint())
                    .clicked()
                {
                    self.export_appearance(true, text);
                }
                if ui.button(text.cancel()).clicked() {
                    self.appearance_target.invalidate();
                    self.appearance_status = None;
                }
            }
        });
        if let Some(path) = self.appearance_target.pending() {
            ui.colored_label(ui.visuals().error_fg_color, text.file_exists(path));
        } else if let Some(status) = &self.appearance_status {
            let color = if status.error {
                ui.visuals().error_fg_color
            } else {
                ui.visuals().weak_text_color()
            };
            ui.label(egui::RichText::new(&status.text).color(color));
        }
    }

    fn import_appearance(&mut self, text: Text) {
        let Some((path, _)) = self.appearance_target.begin(false) else {
            self.appearance_status = Some(FileStatus::error(text.choose_import_path().to_owned()));
            return;
        };
        let result = self.start_file_job(move || {
            let result = appearance::load(Path::new(&path));
            FileResult::Import(path, result)
        });
        self.appearance_status = Some(match result {
            Ok(()) => FileStatus::ok(text.reading_appearance().into()),
            Err(error) => FileStatus::error(text.cannot_import(&error.to_string())),
        });
    }

    fn export_appearance(&mut self, overwrite: bool, text: Text) {
        let Some((path, revision)) = self.appearance_target.begin(overwrite) else {
            let message = if overwrite {
                text.overwrite_needs_export()
            } else {
                text.choose_export_path()
            };
            self.appearance_status = Some(FileStatus::error(message.into()));
            return;
        };
        let current = Appearance::current(&self.params, &self.theme);
        let shown = path.clone();
        let result = self.start_file_job(move || {
            let result = appearance::save(&current, Path::new(&path), overwrite);
            FileResult::Export {
                path,
                revision,
                overwrite,
                result,
            }
        });
        self.appearance_status = Some(match result {
            Ok(()) => FileStatus::ok(text.writing_appearance().into()),
            Err(error) => FileStatus::error(text.cannot_export(&shown, &error.to_string())),
        });
    }

    /// Measurement export window: a path, the format and one explicit action.
    fn measurement_window(&mut self, ctx: &egui::Context, text: Text) {
        if !self.show_measurement {
            return;
        }
        let mut open = true;
        let window = egui::Window::new(text.measurement_export())
            .open(&mut open)
            .collapsible(false)
            .resizable(false)
            .default_width(460.0)
            .show(ctx, |ui| self.measurement_contents(ui, text));
        if !open
            || window.is_some_and(|window| {
                ctx.input(|input| {
                    input.pointer.any_pressed()
                        && input
                            .pointer
                            .interact_pos()
                            .is_some_and(|p| !window.response.rect.contains(p))
                })
            })
        {
            self.measurement_target.invalidate();
        }
        self.show_measurement = open;
    }

    fn measurement_contents(&mut self, ui: &mut egui::Ui, text: Text) {
        ui.label(
            egui::RichText::new(text.measurement_export_note())
                .small()
                .color(ui.visuals().weak_text_color()),
        );
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            ui.label(text.file());
            let mut path = self.measurement_target.path().to_owned();
            if ui
                .add(
                    egui::TextEdit::singleline(&mut path)
                        .desired_width(330.0)
                        .hint_text(text.measurement_path_hint()),
                )
                .changed()
            {
                self.measurement_target.set_path(path);
            }
        });
        ui.horizontal(|ui| {
            ui.label(text.measurement_format());
            for format in [measurement::Format::Csv, measurement::Format::Json] {
                let label = match format {
                    measurement::Format::Csv => "CSV",
                    measurement::Format::Json => "JSON",
                };
                if ui
                    .selectable_label(self.measurement_format == format, label)
                    .clicked()
                    && self.measurement_format != format
                {
                    self.change_measurement_format(format);
                }
            }
        });
        let mut include = self.measurement_include_path;
        if ui
            .checkbox(&mut include, text.include_source_path())
            .on_hover_text(text.include_source_path_hint())
            .changed()
        {
            self.measurement_include_path = include;
            self.measurement_target.invalidate();
        }
        ui.horizontal(|ui| {
            let enabled = !self.file_io_busy();
            if ui
                .add_enabled(enabled, egui::Button::new(text.export()))
                .on_hover_text(text.measurement_export_hint())
                .clicked()
            {
                self.export_measurement(false, text);
            }
            if self.measurement_target.pending().is_some() {
                if ui
                    .add_enabled(enabled, egui::Button::new(text.overwrite()))
                    .on_hover_text(text.overwrite_hint())
                    .clicked()
                {
                    self.export_measurement(true, text);
                }
                if ui.button(text.cancel()).clicked() {
                    self.measurement_target.invalidate();
                    self.measurement_status = None;
                }
            }
        });
        if let Some(path) = self.measurement_target.pending() {
            ui.colored_label(ui.visuals().error_fg_color, text.file_exists(path));
        } else if let Some(status) = &self.measurement_status {
            let color = if status.error {
                ui.visuals().error_fg_color
            } else {
                ui.visuals().weak_text_color()
            };
            ui.label(egui::RichText::new(&status.text).color(color));
        }
    }

    /// Switches the file format; the default file name follows it.
    fn change_measurement_format(&mut self, format: measurement::Format) {
        let old_default = settings::default_measurement_path(self.measurement_format.extension())
            .map(|path| path.display().to_string());
        if old_default.as_deref() == Some(self.measurement_target.path()) {
            if let Some(path) = settings::default_measurement_path(format.extension()) {
                self.measurement_target.set_path(path.display().to_string());
            }
        }
        self.measurement_format = format;
        self.measurement_target.invalidate();
    }

    fn export_measurement(&mut self, overwrite: bool, text: Text) {
        let Some((path, revision)) = self.measurement_target.begin(overwrite) else {
            let message = if overwrite {
                text.overwrite_needs_export()
            } else {
                text.choose_export_path()
            };
            self.measurement_status = Some(FileStatus::error(message.into()));
            return;
        };
        // Copy every value now, on the UI thread, so the file describes this instant even
        // though the measurement keeps running while the worker writes it.
        let snapshot = measurement::Snapshot::capture(
            &self.shared,
            &self.params,
            &self.source,
            self.input_channels,
            self.measurement_include_path,
            SystemTime::now(),
        );
        let format = self.measurement_format;
        let shown = path.clone();
        let result = self.start_file_job(move || {
            let result = measurement::save(&snapshot, format, Path::new(&path), overwrite);
            FileResult::Measurement {
                path,
                revision,
                overwrite,
                result,
            }
        });
        self.measurement_status = Some(match result {
            Ok(()) => FileStatus::ok(text.writing_measurement().into()),
            Err(error) => FileStatus::error(text.cannot_export(&shown, &error.to_string())),
        });
    }

    fn file_io_busy(&self) -> bool {
        self.file_io.as_ref().is_ok_and(Worker::busy)
    }

    fn start_file_job(
        &mut self,
        job: impl FnOnce() -> FileResult + Send + 'static,
    ) -> Result<(), String> {
        self.file_io
            .as_mut()
            .map_err(|e| e.to_string())?
            .start(job)
            .map_err(|e| e.to_string())
    }

    fn start_settings_save(&mut self, text: Text) {
        if self.file_io_busy() {
            return;
        }
        if let Some(settings) = self.pending_settings.take() {
            if let Err(error) = self.start_file_job(move || FileResult::Settings(settings.save())) {
                self.finish_settings_save(Err(anyhow::anyhow!(error)), text);
            }
        }
    }

    fn finish_settings_save(&mut self, result: anyhow::Result<()>, text: Text) {
        let imported = self.import_awaiting_save.is_some();
        if let Some(path) = self.import_awaiting_save.take() {
            self.appearance_status = Some(FileStatus::ok(text.imported(&path)));
        }
        match result {
            Ok(()) => self.import_save_warning = None,
            Err(error) if imported => {
                self.import_save_warning = Some(text.settings_not_saved(&format!("{error:#}")));
            }
            Err(_) => {}
        }
    }

    fn poll_file_job(&mut self, ctx: &egui::Context, text: Text) {
        let Ok(worker) = &mut self.file_io else {
            return;
        };
        let result = match worker.poll() {
            Ok(Some(result)) => result,
            Ok(None) => return,
            Err(error) => {
                if std::mem::take(&mut self.target_preset_job) {
                    self.settings_ui
                        .complete_preset_request(Err(target_presets::Error::Unavailable));
                } else if self.import_awaiting_save.is_some() {
                    self.finish_settings_save(Err(error.into()), text);
                } else {
                    self.appearance_status = Some(FileStatus::error(error.to_string()));
                }
                return;
            }
        };
        match result {
            FileResult::TargetPresets(result) => {
                self.target_preset_job = false;
                self.settings_ui.complete_preset_request(result);
            }
            FileResult::Import(path, Ok(imported)) => {
                let setter = ParamSetter {
                    raw_context: &self.context,
                };
                appearance::apply(&imported, &self.params, &setter);
                self.theme = imported.theme;
                apply_visuals(ctx, &self.theme);
                self.appearance_status = Some(FileStatus::ok(text.imported_saving(&path)));
                self.import_awaiting_save = Some(path);
                self.save_settings();
            }
            FileResult::Import(_, Err(error)) => {
                self.appearance_status =
                    Some(FileStatus::error(text.cannot_import(&error.to_string())));
            }
            FileResult::Export {
                path,
                revision,
                overwrite,
                result,
            } => {
                self.appearance_status = match result {
                    Ok(()) => Some(FileStatus::ok(text.exported(&path))),
                    Err(appearance::Error::Exists)
                        if !overwrite
                            && self.appearance_target.offer_overwrite(&path, revision) =>
                    {
                        None
                    }
                    Err(error) => Some(FileStatus::error(
                        text.cannot_export(&path, &error.to_string()),
                    )),
                };
            }
            FileResult::Measurement {
                path,
                revision,
                overwrite,
                result,
            } => {
                self.measurement_status = match result {
                    Ok(()) => Some(FileStatus::ok(text.exported(&path))),
                    Err(file_out::WriteError::Exists)
                        if !overwrite
                            && self.measurement_target.offer_overwrite(&path, revision) =>
                    {
                        None
                    }
                    Err(error) => Some(FileStatus::error(
                        text.cannot_export(&path, &error.to_string()),
                    )),
                };
            }
            FileResult::Settings(result) => self.finish_settings_save(result, text),
        }
    }

    /// Starts a file dropped on the window.
    fn take_dropped_file(&mut self, ctx: &egui::Context) {
        let dropped = ctx.input(|i| {
            i.raw
                .dropped_files
                .iter()
                .find_map(|f| f.path.as_ref().map(|p| p.display().to_string()))
        });
        if let Some(path) = dropped {
            self.file = path.clone();
            self.select(Source::File { path });
            self.save_settings();
        }
    }
    fn draw_editor(&mut self, ctx: &egui::Context, text: Text) {
        egui::CentralPanel::default()
            .frame(
                egui::Frame::central_panel(&ctx.style())
                    .inner_margin(egui::Margin::same(editor::CHROME_MARGIN)),
            )
            .show(ctx, |ui| {
                ui.scope(|ui| {
                    self.audio_bar(ui, text);
                    if let Some(warning) = &self.import_save_warning {
                        ui.add(
                            egui::Label::new(
                                egui::RichText::new(warning).color(ui.visuals().error_fg_color),
                            )
                            .truncate(),
                        )
                        .on_hover_text(warning);
                    }
                    if matches!(self.source, Source::File { .. }) {
                        self.playback_bar(ui, text);
                    }
                });
                ui.separator();
                editor::draw(
                    ui,
                    &self.params,
                    &self.shared,
                    &self.theme,
                    &mut self.playout,
                    &mut self.scope,
                    &mut self.history,
                    &mut self.spectrum,
                    None,
                    text,
                    // The standalone application has no sidechain input to compare against.
                    false,
                );
            });
        self.draw_settings(ctx, text);
    }

    fn draw_settings(&mut self, ctx: &egui::Context, text: Text) {
        let mut settings = std::mem::take(&mut self.settings_ui);
        let was_appearance_active = settings.appearance_active();
        let params = self.params.clone();
        let setter = ParamSetter {
            raw_context: &StandaloneContext,
        };
        let mut input_channels = self.input_channels;
        let mut embedded_appearance = None;
        let mut native = false;
        let initial_geometry = self.settings_window;
        let root_pressed = ctx.input(|input| input.pointer.any_pressed());
        if ctx.input(|i| i.viewport().close_requested()) {
            settings.close();
        }
        let settings_was_open = settings.is_open();
        let opening_geometry = self.settings_open_geometry;
        let mut draw_panels = |ctx: &egui::Context, class: egui::ViewportClass| {
            let panels = StandaloneSettingsPanels {
                appearance: &mut |ui| self.appearance_contents(ui, text),
                input: &mut |ui| {
                    ui.strong(text.input_channels());
                    for mode in InputChannels::ALL {
                        ui.radio_value(&mut input_channels, mode, mode.label(text));
                    }
                    ui.label(text.input_channels_note());
                },
            };
            if class == egui::ViewportClass::Embedded {
                embedded_appearance =
                    settings.show(ctx, &params, &setter, text, true, false, Some(panels));
            } else {
                native = true;
                settings.show_native(ctx, &params, &setter, text, panels);
                ctx.input(|input| {
                    let info = input.viewport();
                    if let Some(rect) = info.inner_rect {
                        self.settings_window = self
                            .settings_window
                            .with_size([rect.width(), rect.height()]);
                    }
                    self.settings_window.position =
                        info.outer_rect.map(|rect| [rect.min.x, rect.min.y]);
                });
            }
        };
        if settings_was_open {
            // Keep the builder geometry fixed for this opening. Changing it every frame would
            // send a resize/move back to the OS while the user is dragging the window.
            let geometry = opening_geometry.unwrap_or(initial_geometry);
            let mut builder = egui::ViewportBuilder::default()
                .with_title(format!("Shirabe — {}", text.settings()))
                .with_inner_size(geometry.size)
                .with_min_inner_size(SettingsWindowGeometry::MIN_SIZE)
                .with_resizable(true);
            if let Some(position) = geometry.position {
                builder = builder.with_position(position);
            }
            ctx.show_viewport_immediate(
                egui::ViewportId::from_hash_of("shirabe-native-settings"),
                builder,
                &mut draw_panels,
            );
            if native && settings.is_open() {
                self.settings_open_geometry = Some(geometry);
            } else if self.settings_open_geometry.take().is_some() {
                self.save_settings();
            }
        } else {
            // Running the embedded path while closed still applies an asynchronous preset Load.
            draw_panels(ctx, egui::ViewportClass::Embedded);
        }
        if was_appearance_active
            && (!settings.appearance_active()
                || if native {
                    root_pressed
                } else {
                    embedded_appearance.is_none_or(|rect| {
                        ctx.input(|input| {
                            input.pointer.any_pressed()
                                && input
                                    .pointer
                                    .interact_pos()
                                    .is_some_and(|pos| !rect.contains(pos))
                        })
                    })
                })
        {
            self.appearance_target.invalidate();
        }
        self.settings_ui = settings;
        if input_channels != self.input_channels {
            self.input_channels = input_channels;
            self.select(self.source.clone());
            self.save_settings();
        }
    }
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // Meters move continuously, so redraw every frame.
        ctx.request_repaint();
        // The Japanese interface is offered only when the installed fonts can draw it.
        let japanese = *self
            .japanese
            .get_or_insert_with(|| fonts::has_japanese(ctx));
        let text = self.params.text(japanese);
        self.poll_file_job(ctx, text);
        self.take_dropped_file(ctx);
        self.draw_editor(ctx, text);
        self.save_if_changed();
        if !self.file_io_busy() {
            if let Some(request) = self.settings_ui.take_preset_request() {
                match self.start_file_job(move || FileResult::TargetPresets(request.run())) {
                    Ok(()) => self.target_preset_job = true,
                    Err(_) => self
                        .settings_ui
                        .complete_preset_request(Err(target_presets::Error::Unavailable)),
                }
            }
        }
        self.measurement_window(ctx, text);
        self.start_settings_save(text);
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        // Give ordinary settings saves time to finish, but never join a worker
        // that may be blocked indefinitely inside the filesystem.
        let deadline = Instant::now() + Duration::from_millis(250);
        if let Ok(worker) = &mut self.file_io {
            let _ = worker.receive(deadline.saturating_duration_since(Instant::now()));
        }
        self.save_settings();
        let text = self.params.text(self.japanese.unwrap_or(false));
        self.start_settings_save(text);
        if let Ok(worker) = &mut self.file_io {
            let _ = worker.receive(deadline.saturating_duration_since(Instant::now()));
        }
    }
}

/// Applies the colours that egui paints panels and windows with. The meter widgets take their
/// colours from [`Theme`] directly.
fn apply_visuals(ctx: &egui::Context, theme: &Theme) {
    ctx.set_visuals_of(egui::Theme::Dark, theme.visuals());
}

/// Label of the file entry in the source list and the combo.
fn file_label(text: Text, path: &str) -> String {
    if path.trim().is_empty() {
        text.audio_file().to_owned()
    } else {
        let name = std::path::Path::new(path)
            .file_name()
            .map_or_else(|| path.to_owned(), |n| n.to_string_lossy().into_owned());
        text.audio_file_named(&name)
    }
}

/// The audio API cpal uses by default, if it is in `hosts`.
fn cpal_default_host(hosts: &[String]) -> String {
    let name = cpal::default_host().id().name().to_owned();
    if hosts.contains(&name) {
        name
    } else {
        hosts.first().cloned().unwrap_or_default()
    }
}

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("Shirabe Meter Suite")
            .with_inner_size([820.0, 560.0])
            .with_min_inner_size([640.0, 380.0]),
        ..Default::default()
    };
    eframe::run_native(
        "Shirabe Meter Suite",
        options,
        Box::new(|cc| Ok(Box::new(App::new(cc)))),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use shirabe_ui::i18n::Lang;

    #[test]
    fn settings_uses_a_child_viewport_only_when_the_backend_supports_it() {
        use std::cell::Cell;
        use std::rc::Rc;

        let calls = Rc::new(Cell::new(0));
        let record = calls.clone();
        egui::Context::set_immediate_viewport_renderer(move |ctx, mut child| {
            assert_eq!(child.ids.parent, egui::ViewportId::ROOT);
            assert_eq!(child.builder.inner_size, Some(egui::vec2(520.0, 560.0)));
            record.set(record.get() + 1);
            let size = SettingsWindowGeometry::MIN_SIZE.into();
            let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, size);
            let mut input = egui::RawInput {
                viewport_id: child.ids.this,
                screen_rect: Some(screen),
                ..Default::default()
            };
            input.viewports.insert(
                child.ids.this,
                egui::ViewportInfo {
                    parent: Some(child.ids.parent),
                    ..Default::default()
                },
            );
            let frame = ctx.run(input, |ctx| (child.viewport_ui_cb)(ctx));
            for label in ["Loudness", "Appearance", "Input", "Target presets"] {
                assert!(
                    frame
                        .shapes
                        .iter()
                        .any(|shape| matches!(&shape.shape, egui::Shape::Text(t)
                    if t.galley.text() == label && screen.contains_rect(t.visual_bounding_rect())
                    && shape.clip_rect.contains_rect(t.visual_bounding_rect()))),
                    "missing or clipped native Settings label: {label}"
                );
            }
        });
        for embed in [true, false] {
            let ctx = egui::Context::default();
            ctx.set_embed_viewports(embed);
            let mut app = App::with_state(
                &eframe::CreationContext::_new_kittest(ctx.clone()),
                &Settings::default(),
                "ALSA".into(),
            );
            // Drive the real Settings button, keeping layout and presentation linked.
            let mut render = |events| {
                ctx.run(
                    egui::RawInput {
                        events,
                        ..Default::default()
                    },
                    |ctx| app.draw_editor(ctx, Text::new(Lang::English, true)),
                )
            };
            let frame = render(vec![]);
            let pos = frame
                .shapes
                .iter()
                .find_map(|shape| match &shape.shape {
                    egui::Shape::Text(t) if t.galley.text() == "Settings" => {
                        Some(t.visual_bounding_rect().center())
                    }
                    _ => None,
                })
                .unwrap();
            let _ = render(vec![egui::Event::PointerMoved(pos)]);
            for pressed in [true, false] {
                let _ = render(vec![egui::Event::PointerButton {
                    pos,
                    pressed,
                    button: egui::PointerButton::Primary,
                    modifiers: egui::Modifiers::NONE,
                }]);
            }
            assert_eq!(calls.get(), i32::from(!embed));
        }
    }

    #[test]
    fn toolbar_actions_and_long_source_fit_at_each_size_and_scale() {
        let device = "マイク配列 (2- デジタルマイク向けインテル® スマート・サウンド・テクノロジー)"
            .repeat(4);
        for lang in Lang::ALL {
            let text = Text::new(lang, true);
            for scale in [1.0, 1.25, 1.5] {
                for (width, height) in [
                    (640.0, 380.0),
                    (820.0, 560.0),
                    (1280.0, 800.0),
                    (2560.0, 1368.0),
                ] {
                    let ctx = egui::Context::default();
                    let mut app = App::with_state(
                        &eframe::CreationContext::_new_kittest(ctx.clone()),
                        &Settings {
                            source: Some(Source::None),
                            ..Default::default()
                        },
                        "WASAPI".into(),
                    );
                    app.source = Source::Input {
                        host: "WASAPI".into(),
                        device: device.clone(),
                    };
                    app.inputs = vec![Choice {
                        source: app.source.clone(),
                        label: device.clone(),
                    }];
                    let screen =
                        egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(width, height));
                    let mut render = |events, time| {
                        let mut input = egui::RawInput {
                            screen_rect: Some(screen),
                            events,
                            time: Some(time),
                            ..Default::default()
                        };
                        input
                            .viewports
                            .get_mut(&egui::ViewportId::ROOT)
                            .unwrap()
                            .native_pixels_per_point = Some(scale);
                        ctx.run(input, |ctx| app.draw_editor(ctx, text))
                    };
                    render(vec![], 0.0);
                    let frame = render(vec![], 0.1);
                    let find = |label: &str| {
                        frame
                            .shapes
                            .iter()
                            .find_map(|shape| match &shape.shape {
                                egui::Shape::Text(t) if t.galley.text() == label => {
                                    let rect = t.visual_bounding_rect();
                                    assert!(
                                        shape.clip_rect.contains_rect(rect),
                                        "{lang:?} {width} @{scale}: clipped {label}: {rect:?} outside {:?}", shape.clip_rect
                                    );
                                    Some((t, rect))
                                }
                                _ => None,
                            })
                            .unwrap_or_else(|| panic!("missing {label}"))
                    };
                    let action_labels = [text.settings(), text.pause(), text.reset()];
                    let settings = find(action_labels[0]).1;
                    assert!(
                        (settings.center().y - find(text.measurement_export()).1.center().y).abs()
                            <= 3.0,
                        "Export and Settings must share the same row"
                    );
                    let mut widgets = Vec::new();
                    for (label, button) in [
                        (text.audio_api(), false),
                        ("WASAPI", true),
                        (text.source(), false),
                        (&device, true),
                        (text.refresh(), true),
                        (text.measurement_export(), true),
                        (text.settings(), true),
                        (text.pause(), true),
                        (text.reset(), true),
                        ("Shirabe", false),
                        (&format!("{} --", text.corr()), false),
                        (&format!("{} --", text.bal()), false),
                    ] {
                        let (_, ink) = find(label);
                        let rect = if button {
                            frame
                                .shapes
                                .iter()
                                .filter_map(|s| match &s.shape {
                                    egui::Shape::Rect(r) if r.rect.contains_rect(ink) => {
                                        Some(r.rect)
                                    }
                                    _ => None,
                                })
                                .min_by(|a, b| a.area().total_cmp(&b.area()))
                                .unwrap()
                        } else {
                            ink
                        };
                        assert!(
                            screen.shrink(7.0).contains_rect(rect),
                            "{label} outside chrome margins: {rect:?}"
                        );
                        if button {
                            assert!(
                                rect.height() >= 23.0
                                    && rect.shrink2(egui::vec2(7.0, 2.0)).contains_rect(ink),
                                "{label} lacks padding: {ink:?} in {rect:?}"
                            );
                        }
                        assert!(
                            widgets.iter().all(|r: &egui::Rect| !r.intersects(rect)),
                            "{label} overlaps another widget"
                        );
                        widgets.push(rect);
                    }
                    let (galley, ink) = find(&device);
                    assert_eq!(galley.galley.pixels_per_point, scale);
                    if width == 2560.0 {
                        assert!(!galley.galley.elided, "the source combo did not grow");
                    }
                    if width == 640.0 {
                        assert!(galley.galley.elided);
                        assert_eq!(galley.galley.rows[0].glyphs.last().unwrap().chr, '…');
                        let at = ink.center();
                        render(vec![egui::Event::PointerMoved(at)], 0.2);
                        let hovered = render(vec![], 1.2);
                        let hovered = if hovered.shapes.iter().any(|s| matches!(&s.shape, egui::Shape::Text(t) if t.galley.text() == device && !t.galley.elided)) { hovered } else { render(vec![], 1.3) };
                        assert!(hovered.shapes.iter().any(|s| matches!(&s.shape, egui::Shape::Text(t) if t.galley.text() == device && !t.galley.elided)), "full device name missing from tooltip");
                    }
                }
            }
        }
    }

    #[test]
    fn the_minimum_window_keeps_target_readout_with_file_transport() {
        let ctx = egui::Context::default();
        let mut app = App::with_state(
            &eframe::CreationContext::_new_kittest(ctx.clone()),
            &Settings {
                source: Some(Source::File {
                    path: "mix.wav".into(),
                }),
                params: [("ld_tgt".into(), 5.0), ("osc_on".into(), 1.0)].into(),
                ..Default::default()
            },
            "ALSA".into(),
        );
        app.source = Source::File {
            path: "mix.wav".into(),
        };
        app.file = "mix.wav".into();
        let text = Text::new(Lang::English, true);
        let input = || egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(640.0, 380.0),
            )),
            ..Default::default()
        };
        // Let the top panel finish its first sizing pass before checking painted labels.
        let _ = ctx.run(input(), |ctx| app.draw_editor(ctx, text));
        for unstable in [false, true] {
            app.shared.loudness.range.store(unstable.then_some(0.0));
            let output = ctx.run(input(), |ctx| app.draw_editor(ctx, text));
            let texts = output
                .shapes
                .iter()
                .filter_map(|clipped| {
                    if let egui::Shape::Text(text) = &clipped.shape {
                        Some((
                            text.galley.text(),
                            text.visual_bounding_rect(),
                            clipped.clip_rect,
                        ))
                    } else {
                        None
                    }
                })
                .collect::<Vec<_>>();
            let find = |label: &str| {
                let (_, bounds, clip) = texts
                    .iter()
                    .find(|(drawn, _, _)| *drawn == label)
                    .unwrap_or_else(|| panic!("missing {label:?}, unstable={unstable}"));
                assert!(clip.contains_rect(*bounds), "{label} clipped");
                *bounds
            };
            find("Settings");
            assert!(!texts.iter().any(|(label, _, _)| matches!(
                *label,
                "Appearance" | "Presets" | "Test oscillator"
            )));
            find(text.play());
            find("TEST TONE  -18 dBFS  ·  1 kHz");
            let (heading, target) = (find("INTEGRATED"), find("-14 / -1"));
            let panel = output
                .shapes
                .iter()
                .find_map(|clipped| match &clipped.shape {
                    egui::Shape::Rect(panel)
                        if panel.fill == app.theme.panel && panel.rect.contains_rect(heading) =>
                    {
                        Some(panel.rect)
                    }
                    _ => None,
                })
                .unwrap();
            assert!(panel.contains_rect(target));
            assert!(find(text.time()).bottom() <= target.top());
            if unstable {
                let note = find(text.lra_note());
                assert!(panel.contains_rect(note) && target.bottom() <= note.top());
            }
        }
    }

    #[test]
    fn settings_panels_fit_at_minimum_size_in_both_languages() {
        for (lang, labels) in [
            (
                Lang::English,
                &[
                    "Settings",
                    "Appearance",
                    "Appearance preset",
                    "File",
                    "Import",
                    "Export",
                ][..],
            ),
            (
                Lang::Japanese,
                &[
                    "設定",
                    "外観",
                    "外観プリセット",
                    "ファイル",
                    "読み込み",
                    "書き出し",
                ][..],
            ),
            (
                Lang::English,
                &[
                    "Settings",
                    "Input",
                    "Input channels",
                    "Auto",
                    "Mono (L)",
                    "Mono (R)",
                    "Mono (L+R average)",
                ][..],
            ),
            (
                Lang::Japanese,
                &[
                    "設定",
                    "入力",
                    "入力チャンネル",
                    "自動",
                    "モノラル（L）",
                    "モノラル（R）",
                    "モノラル（L+R 平均）",
                ][..],
            ),
        ] {
            let ctx = egui::Context::default();
            let mut app = App::with_state(
                &eframe::CreationContext::_new_kittest(ctx.clone()),
                &Settings {
                    source: Some(Source::None),
                    ..Default::default()
                },
                "ALSA".into(),
            );
            let text = Text::new(lang, true);
            let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(640.0, 380.0));
            let mut render = |events| {
                ctx.run(
                    egui::RawInput {
                        screen_rect: Some(screen),
                        events,
                        ..Default::default()
                    },
                    |ctx| app.draw_editor(ctx, text),
                )
            };
            let point = |frame: &egui::FullOutput, label| {
                frame
                    .shapes
                    .iter()
                    .rev()
                    .find_map(|shape| {
                        if let egui::Shape::Text(t) = &shape.shape {
                            let bounds = t.visual_bounding_rect();
                            if t.galley.text() == label
                                && shape.clip_rect.contains_rect(bounds)
                                && screen.contains_rect(bounds)
                            {
                                return Some(bounds.center());
                            }
                        }
                        None
                    })
                    .unwrap_or_else(|| panic!("missing or clipped: {label}"))
            };
            let mut frame = render(vec![]);
            for label in &labels[..2] {
                let pos = point(&frame, *label);
                let _ = render(vec![egui::Event::PointerMoved(pos)]);
                for pressed in [true, false] {
                    let _ = render(vec![egui::Event::PointerButton {
                        pos,
                        pressed,
                        button: egui::PointerButton::Primary,
                        modifiers: egui::Modifiers::NONE,
                    }]);
                }
                frame = render(vec![]);
            }
            for label in &labels[2..] {
                point(&frame, *label);
            }
        }
    }

    #[test]
    fn the_file_label_follows_the_interface_language() {
        let english = Text::new(Lang::English, true);
        let japanese = Text::new(Lang::Japanese, true);
        assert_eq!(file_label(english, ""), "Audio file");
        assert_eq!(file_label(japanese, ""), "音声ファイル");
        let path = std::path::Path::new("music").join("mix v2.wav");
        let path = path.to_string_lossy();
        assert_eq!(file_label(english, &path), "Audio file: mix v2.wav");
        assert_eq!(file_label(japanese, &path), "音声ファイル: mix v2.wav");
    }
}
