//! Shared target preset section; file requests are dispatched by the caller.

use nih_plug::prelude::ParamSetter;
use shirabe_ui::{egui, i18n::Text};

use crate::target_presets::{
    BuiltIn, Change, Error, Preset, Request, Response, SourceTier, Values, MAX_NAME, MAX_NOTE,
};
use crate::ShirabeParams;

#[derive(Clone, PartialEq, Eq)]
enum Selection {
    BuiltIn(BuiltIn),
    User(String),
}

impl Selection {
    fn label(&self, text: Text) -> String {
        match self {
            Self::BuiltIn(builtin) if builtin.tier() == SourceTier::CommonlyCited => {
                format!(
                    "{}{}",
                    builtin.name(),
                    text.target_preset_unofficial_suffix()
                )
            }
            Self::BuiltIn(builtin) => builtin.name().into(),
            Self::User(name) => abbreviated(name),
        }
    }

    fn note(&self, text: Text) -> Option<&'static str> {
        match self {
            Self::BuiltIn(builtin) if builtin.tier() == SourceTier::CommonlyCited => {
                Some(text.target_preset_unofficial_note())
            }
            Self::BuiltIn(builtin) if builtin.true_peak_ceiling().is_none() => {
                Some(text.target_preset_no_peak_ceiling())
            }
            _ => None,
        }
    }
}

#[derive(Default)]
enum Status {
    #[default]
    None,
    Saved,
    Applied,
    Error(Error),
}

/// One window's UI state. It never reads or writes files directly.
#[doc(hidden)]
pub struct TargetPresetUi {
    presets: Vec<Preset>,
    selection: Option<Selection>,
    name: String,
    note: String,
    confirm: Option<Preset>,
    request: Option<Request>,
    select_after: Option<String>,
    busy: bool,
    status: Status,
    apply: Option<Values>,
}

impl Default for TargetPresetUi {
    fn default() -> Self {
        Self {
            presets: Vec::new(),
            selection: None,
            name: String::new(),
            note: String::new(),
            confirm: None,
            request: Some(Request::Read),
            select_after: None,
            busy: false,
            status: Status::None,
            apply: None,
        }
    }
}

impl TargetPresetUi {
    pub fn take_request(&mut self) -> Option<Request> {
        let request = self.request.take()?;
        self.busy = true;
        Some(request)
    }

    pub fn complete(&mut self, result: Result<Response, Error>) {
        self.busy = false;
        let select_after = self.select_after.take();
        self.status = match result {
            Err(error) => Status::Error(error),
            Ok(response) => {
                self.presets = response.presets;
                if let Some(name) = select_after {
                    self.select(Some(Selection::User(name)));
                } else if matches!(self.selection, Some(Selection::User(_))) {
                    let selection = self.selection.take();
                    self.select(selection);
                }
                self.apply = response.applied;
                if self.apply.is_some() {
                    Status::Applied
                } else if response.changed {
                    Status::Saved
                } else {
                    Status::None
                }
            }
        };
    }

    fn selected_user(&self) -> Option<&Preset> {
        if let Some(Selection::User(name)) = &self.selection {
            self.presets.iter().find(|preset| &preset.name == name)
        } else {
            None
        }
    }

    fn select(&mut self, selection: Option<Selection>) {
        self.selection = selection;
        self.confirm = None;
        if let Some(preset) = self.selected_user() {
            let (name, note) = (preset.name.clone(), preset.note.clone());
            self.name = name;
            self.note = note.unwrap_or_default();
        } else {
            if matches!(self.selection, Some(Selection::User(_))) {
                self.selection = None;
            }
            self.name.clear();
            self.note.clear();
        }
    }

    fn queue(&mut self, request: Request, select_after: Option<String>) {
        self.confirm = None;
        self.status = Status::None;
        self.request = Some(request);
        self.select_after = select_after;
    }

    pub(super) fn apply_pending(&mut self, params: &ShirabeParams, setter: &ParamSetter) {
        if let Some(values) = self.apply.take() {
            values.apply(params, setter);
        }
    }

    pub(super) fn dismiss(&mut self) {
        self.confirm = None;
    }

    pub(super) fn contents(
        &mut self,
        ui: &mut egui::Ui,
        params: &ShirabeParams,
        setter: &ParamSetter,
        text: Text,
    ) {
        ui.add_enabled_ui(!self.busy && self.request.is_none(), |ui| {
            self.controls(ui, params, setter, text);
        });
        if self.busy || self.request.is_some() {
            ui.label(text.target_preset_working());
        } else {
            match &self.status {
                Status::None => {}
                Status::Saved => {
                    ui.label(text.target_preset_saved());
                }
                Status::Applied => {
                    ui.label(text.target_preset_loaded());
                }
                Status::Error(error) => {
                    ui.colored_label(ui.visuals().error_fg_color, message(error, text));
                }
            }
        }
    }

    fn controls(
        &mut self,
        ui: &mut egui::Ui,
        params: &ShirabeParams,
        setter: &ParamSetter,
        text: Text,
    ) {
        let mut selection = self.selection.clone();
        ui.horizontal_wrapped(|ui| {
            let selected_text = match &selection {
                Some(Selection::User(name)) => name.clone(),
                Some(selected) => selected.label(text),
                None => text.target_preset_choose().into(),
            };
            let response = ui
                .allocate_ui_with_layout(
                    egui::vec2(
                        crate::editor::SETTINGS_COMBO_WIDTH,
                        ui.spacing().interact_size.y,
                    ),
                    egui::Layout::left_to_right(egui::Align::Center),
                    |ui| {
                        egui::ComboBox::from_id_salt("target-preset-selection")
                            .width(ui.available_width())
                            .truncate()
                            .selected_text(selected_text.as_str())
                            .height(195.0)
                            .show_ui(ui, |ui| {
                                for (tier, heading) in [
                                    (SourceTier::Official, text.target_preset_official()),
                                    (
                                        SourceTier::CommonlyCited,
                                        text.target_preset_commonly_cited(),
                                    ),
                                ] {
                                    ui.strong(heading);
                                    for preset in BuiltIn::ALL
                                        .into_iter()
                                        .filter(|preset| preset.tier() == tier)
                                    {
                                        let row = Selection::BuiltIn(preset);
                                        let label = row.label(text);
                                        let note = row.note(text);
                                        let response =
                                            ui.selectable_value(&mut selection, Some(row), label);
                                        if let Some(note) = note {
                                            response.on_hover_text(note);
                                        }
                                    }
                                    ui.separator();
                                }
                                ui.strong(text.target_preset_user());
                                for preset in &self.presets {
                                    ui.selectable_value(
                                        &mut selection,
                                        Some(Selection::User(preset.name.clone())),
                                        abbreviated(&preset.name),
                                    )
                                    .on_hover_text(&preset.name);
                                }
                            })
                            .response
                    },
                )
                .inner;
            if matches!(&self.selection, Some(Selection::User(_))) {
                response.on_hover_text(selected_text);
            }
            if selection != self.selection {
                self.select(selection);
            }
            if ui
                .add_enabled(
                    self.selection.is_some(),
                    egui::Button::new(text.target_preset_load()),
                )
                .clicked()
            {
                match &self.selection {
                    Some(Selection::BuiltIn(preset)) => {
                        preset.apply(params, setter);
                        self.status = Status::Applied;
                        self.confirm = None;
                    }
                    Some(Selection::User(name)) => self.queue(Request::Load(name.clone()), None),
                    None => {}
                }
            }
            if ui.button(text.refresh()).clicked() {
                self.queue(Request::Read, None);
            }
        });
        if let Some(note) = self
            .selection
            .as_ref()
            .and_then(|selected| selected.note(text))
        {
            ui.label(note);
        }
        ui.add(
            egui::TextEdit::singleline(&mut self.name)
                .hint_text(text.target_preset_name())
                .char_limit(MAX_NAME)
                .desired_width(310.0),
        );
        ui.add(
            egui::TextEdit::singleline(&mut self.note)
                .hint_text(text.target_preset_note())
                .char_limit(MAX_NOTE)
                .desired_width(310.0),
        );
        let name = self.name.trim().to_owned();
        let note = (!self.note.is_empty()).then(|| self.note.clone());
        let previous = self.selected_user().cloned();
        ui.horizontal_wrapped(|ui| {
            if ui
                .add_enabled(
                    !name.is_empty(),
                    egui::Button::new(text.target_preset_save_as()),
                )
                .clicked()
            {
                let record = Preset {
                    name: name.clone(),
                    note: note.clone(),
                    values: Values::current(params),
                };
                self.queue(Request::Change(Change::Save(record)), Some(name.clone()));
            }
            if let Some(Selection::BuiltIn(preset)) = self.selection {
                if ui
                    .add_enabled(
                        !name.is_empty(),
                        egui::Button::new(text.target_preset_duplicate()),
                    )
                    .clicked()
                {
                    let record = Preset {
                        name: name.clone(),
                        note: note.clone(),
                        values: preset.values(params),
                    };
                    self.queue(Request::Change(Change::Save(record)), Some(name.clone()));
                }
            } else if let Some(previous) = previous {
                if ui.button(text.target_preset_overwrite()).clicked() {
                    let replacement = Preset {
                        name: previous.name.clone(),
                        note,
                        values: Values::current(params),
                    };
                    let selected = previous.name.clone();
                    self.queue(
                        Request::Change(Change::Overwrite {
                            previous: previous.clone(),
                            replacement,
                        }),
                        Some(selected),
                    );
                }
                if ui
                    .add_enabled(
                        !name.is_empty() && name != previous.name,
                        egui::Button::new(text.target_preset_rename()),
                    )
                    .clicked()
                {
                    self.queue(
                        Request::Change(Change::Rename {
                            previous: previous.clone(),
                            name: name.clone(),
                        }),
                        Some(name),
                    );
                }
                if ui.button(text.target_preset_delete()).clicked() {
                    self.confirm = Some(previous);
                }
            }
        });
        if let Some(preset) = self.confirm.clone() {
            ui.separator();
            ui.label(format!(
                "{}: {}",
                text.target_preset_confirm_delete(),
                preset.name
            ));
            ui.horizontal(|ui| {
                if ui.button(text.target_preset_confirm_delete()).clicked() {
                    self.queue(Request::Change(Change::Delete(preset)), None);
                }
                if ui.button(text.cancel()).clicked() {
                    self.confirm = None;
                }
            });
        }
    }
}

fn abbreviated(name: &str) -> String {
    let mut chars = name.chars();
    let mut short = chars.by_ref().take(24).collect::<String>();
    if chars.next().is_some() {
        short.push('…');
    }
    short
}

fn message(error: &Error, text: Text) -> String {
    match error {
        Error::Io(error) => format!("{}: {error}", text.target_preset_error()),
        Error::Json(error) => format!("{}: {error}", text.target_preset_error()),
        Error::Corrupt(path) => format!("{} {}", text.target_preset_corrupt(), path.display()),
        Error::Version(version) => format!("{}: {version}", text.target_preset_version()),
        Error::InvalidName => text.target_preset_bad_name().into(),
        Error::InvalidValues => text.target_preset_bad_values().into(),
        Error::InvalidNote => text.target_preset_bad_note().into(),
        Error::Duplicate => text.target_preset_duplicate_name().into(),
        Error::Limit => text.target_preset_limit().into(),
        Error::Stale => text.target_preset_stale().into(),
        Error::Unavailable => text.target_preset_unavailable().into(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use nih_plug::prelude::{GuiContext, ParamPtr, PluginApi, PluginState};
    use shirabe_ui::i18n::Lang;

    struct NoEdit;
    impl GuiContext for NoEdit {
        fn plugin_api(&self) -> PluginApi {
            PluginApi::Standalone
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

    #[test]
    fn selected_unofficial_label_renders_in_both_languages_at_minimum_size() {
        let params = ShirabeParams::default();
        let setter = ParamSetter {
            raw_context: &NoEdit,
        };
        for (lang, expected) in [
            (Lang::English, "YouTube (unofficial)"),
            (Lang::Japanese, "YouTube（通説）"),
        ] {
            let text = Text::new(lang, true);
            let ctx = egui::Context::default();
            let mut state = TargetPresetUi {
                request: None,
                ..Default::default()
            };
            state.select(Some(Selection::BuiltIn(BuiltIn::YouTube)));
            let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(640.0, 380.0));
            let mut frame = || {
                ctx.run(
                    egui::RawInput {
                        screen_rect: Some(screen),
                        ..Default::default()
                    },
                    |ctx| {
                        egui::CentralPanel::default()
                            .show(ctx, |ui| state.contents(ui, &params, &setter, text));
                    },
                )
            };
            let output = frame();
            let (bounds, clip) = output
                .shapes
                .iter()
                .find_map(|clipped| match &clipped.shape {
                    egui::Shape::Text(shape) if shape.galley.text() == expected => {
                        Some((shape.visual_bounding_rect(), clipped.clip_rect))
                    }
                    _ => None,
                })
                .unwrap_or_else(|| panic!("missing rendered preset label {expected:?}"));
            assert!(screen.contains_rect(bounds));
            assert!(clip.contains_rect(bounds));
        }
    }
}
