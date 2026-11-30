use std::{
    fs,
    path::PathBuf,
    sync::atomic::{AtomicUsize, Ordering},
};

use shirabe_plugin::{
    target_presets::{Change, Preset, Store, Values},
    ShirabeParams,
};

struct Scratch(PathBuf);
impl Scratch {
    fn new() -> Self {
        static COUNTER: AtomicUsize = AtomicUsize::new(0);
        let root = std::env::temp_dir().join(format!(
            "shirabe-preset-test-{}-{}",
            std::process::id(),
            COUNTER.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&root).unwrap();
        Self(root)
    }
}
impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn preset(name: &str) -> Preset {
    Preset {
        name: name.into(),
        values: Values::current(&ShirabeParams::default()),
        note: Some("納品用".into()),
    }
}

#[test]
fn first_save_round_trips_versioned_json_and_ignores_extra_fields() {
    let scratch = Scratch::new();
    let path = scratch.0.join("target-presets.json");
    let store = Store::new(path.clone());
    let expected = preset("配信用");
    assert!(store.read().unwrap().is_empty());
    store.change(Change::Save(expected.clone())).unwrap();
    let mut document: serde_json::Value =
        serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
    assert_eq!(document["version"], 1);
    assert_eq!(document["presets"][0]["target_lufs"], -24.0);
    assert_eq!(document["presets"][0]["vu_reference_dbfs"], -18.0);
    document["future"] = true.into();
    document["presets"][0]["extra"] = true.into();
    fs::write(&path, serde_json::to_vec(&document).unwrap()).unwrap();
    assert_eq!(store.read().unwrap(), vec![expected]);
}

#[test]
fn corrupt_json_preserves_a_backup_and_never_replaces_the_original_on_save() {
    let scratch = Scratch::new();
    let path = scratch.0.join("target-presets.json");
    let corrupt = b"{not json";
    fs::write(&path, corrupt).unwrap();
    let store = Store::new(path.clone());
    assert!(store.read().is_err());
    assert!(store.change(Change::Save(preset("New"))).is_err());
    assert_eq!(fs::read(path).unwrap(), corrupt);
    assert_eq!(
        fs::read(scratch.0.join("target-presets.json.corrupt")).unwrap(),
        corrupt
    );
}

#[test]
fn a_new_corrupt_file_gets_a_separate_backup_without_repeating_old_copies() {
    let scratch = Scratch::new();
    let path = scratch.0.join("target-presets.json");
    let store = Store::new(path.clone());
    fs::write(&path, b"bad first").unwrap();
    assert!(store.read().is_err());
    fs::write(&path, b"bad second").unwrap();
    assert!(store.read().is_err());
    assert!(store.read().is_err());
    assert_eq!(
        fs::read(path.with_extension("json.corrupt")).unwrap(),
        b"bad first"
    );
    assert_eq!(
        fs::read(path.with_extension("json.corrupt.1")).unwrap(),
        b"bad second"
    );
    assert!(!path.with_extension("json.corrupt.2").exists());
}

#[test]
fn future_schema_has_priority_over_unknown_record_shape() {
    let scratch = Scratch::new();
    let path = scratch.0.join("target-presets.json");
    let future = br#"{"version":2,"presets":{"new-format":true}}"#;
    fs::write(&path, future).unwrap();
    let store = Store::new(path.clone());
    assert!(matches!(
        store.read(),
        Err(shirabe_plugin::target_presets::Error::Version(2))
    ));
    assert_eq!(fs::read(path).unwrap(), future);
    assert!(!scratch.0.join("target-presets.json.corrupt").exists());
}

#[test]
fn names_are_trimmed_unique_and_length_limited() {
    let scratch = Scratch::new();
    let store = Store::new(scratch.0.join("target-presets.json"));
    store.change(Change::Save(preset(" Mix "))).unwrap();
    assert!(store.change(Change::Save(preset("Mix"))).is_err());
    assert!(store
        .change(Change::Save(preset(&"字".repeat(65))))
        .is_err());
    assert_eq!(store.read().unwrap(), vec![preset("Mix")]);
}

#[test]
fn imported_values_are_clamped_and_snapped_by_the_real_parameters() {
    let scratch = Scratch::new();
    let path = scratch.0.join("target-presets.json");
    fs::write(&path, br#"{"version":1,"presets":[{"name":"Test","target_lufs":-100,"tolerance_lu":30,"true_peak_dbtp":-1.2,"vu_reference_dbfs":2}]}"#).unwrap();
    assert_eq!(
        Store::new(path).read().unwrap()[0].values,
        Values {
            target_lufs: -40.0,
            tolerance_lu: 5.0,
            true_peak_dbtp: -1.0,
            vu_reference_dbfs: -8.0,
        }
    );
}

#[cfg(unix)]
#[test]
fn atomic_update_leaves_an_already_open_reader_on_the_previous_data() {
    use std::io::Read;
    let scratch = Scratch::new();
    let path = scratch.0.join("target-presets.json");
    let store = Store::new(path.clone());
    store.change(Change::Save(preset("One"))).unwrap();
    let expected = fs::read(&path).unwrap();
    let mut opened_before_write = fs::File::open(&path).unwrap();
    store.change(Change::Save(preset("Two"))).unwrap();
    let mut old = Vec::new();
    opened_before_write.read_to_end(&mut old).unwrap();
    assert_eq!(old, expected);
    assert_eq!(store.read().unwrap().len(), 2);
    assert!(!scratch.0.read_dir().unwrap().any(|p| p
        .unwrap()
        .path()
        .extension()
        .is_some_and(|ext| ext == "tmp")));
}

#[test]
fn simultaneous_saves_merge_instead_of_losing_changes() {
    let scratch = Scratch::new();
    let path = scratch.0.join("target-presets.json");
    let barrier = std::sync::Barrier::new(16);
    std::thread::scope(|scope| {
        for i in 0..16 {
            let (barrier, path) = (&barrier, path.clone());
            scope.spawn(move || {
                barrier.wait();
                Store::new(path)
                    .change(Change::Save(preset(&format!("Mix {i}"))))
                    .unwrap();
            });
        }
    });
    assert_eq!(Store::new(path).read().unwrap().len(), 16);
}

#[test]
fn mutations_preserve_notes_and_refuse_stale_selections() {
    let scratch = Scratch::new();
    let store = Store::new(scratch.0.join("target-presets.json"));
    let old = preset("Old");
    store.change(Change::Save(old.clone())).unwrap();
    let renamed = Preset {
        name: "New".into(),
        ..old.clone()
    };
    assert_eq!(
        store
            .change(Change::Rename {
                previous: old,
                name: " New ".into()
            })
            .unwrap(),
        vec![renamed.clone()]
    );
    let mut replacement = renamed.clone();
    replacement.values.vu_reference_dbfs = -22.0;
    assert_eq!(
        store
            .change(Change::Overwrite {
                previous: renamed.clone(),
                replacement: replacement.clone()
            })
            .unwrap(),
        vec![replacement.clone()]
    );
    assert!(store.change(Change::Delete(renamed)).is_err());
    assert!(store
        .change(Change::Delete(replacement))
        .unwrap()
        .is_empty());
}

use nih_plug::prelude::{GuiContext, ParamPtr, ParamSetter, PluginApi, PluginState};
use shirabe_plugin::{params::LoudnessTarget, target_presets::BuiltIn};
use std::sync::Mutex;

#[derive(Default)]
struct Context(Mutex<Vec<(char, ParamPtr)>>);
impl GuiContext for Context {
    fn plugin_api(&self) -> PluginApi {
        PluginApi::Clap
    }
    fn request_resize(&self) -> bool {
        false
    }
    unsafe fn raw_begin_set_parameter(&self, ptr: ParamPtr) {
        self.0.lock().unwrap().push(('b', ptr));
    }
    unsafe fn raw_set_parameter_normalized(&self, ptr: ParamPtr, value: f32) {
        self.0.lock().unwrap().push(('s', ptr));
        // SAFETY: All pointers belong to the live parameter object in the test.
        unsafe {
            ptr.set_normalized_value(value);
        }
    }
    unsafe fn raw_end_set_parameter(&self, ptr: ParamPtr) {
        self.0.lock().unwrap().push(('e', ptr));
    }
    fn get_state(&self) -> PluginState {
        unreachable!()
    }
    fn set_state(&self, _: PluginState) {
        unreachable!()
    }
}

#[test]
fn applying_a_user_preset_sets_custom_and_four_values_with_host_gestures() {
    let params = ShirabeParams::default();
    let context = Context::default();
    let values = Values {
        target_lufs: -19.5,
        tolerance_lu: 2.5,
        true_peak_dbtp: -3.5,
        vu_reference_dbfs: -22.0,
    };
    values.apply(
        &params,
        &ParamSetter {
            raw_context: &context,
        },
    );
    assert_eq!(Values::current(&params), values);
    let target = params.target_spec();
    assert_eq!(target.preset, LoudnessTarget::Custom);
    assert_eq!(target.loudness, values.target_lufs);
    assert_eq!(target.tolerance, Some(values.tolerance_lu));
    assert_eq!(target.true_peak_ceiling, values.true_peak_dbtp);
    let events = context.0.lock().unwrap();
    assert_eq!(events.len(), 15);
    use nih_plug::prelude::Param;
    for (gesture, expected) in events.chunks_exact(3).zip([
        params.custom_loudness.as_ptr(),
        params.custom_tolerance.as_ptr(),
        params.custom_true_peak.as_ptr(),
        params.vu_reference.as_ptr(),
        params.loudness_target.as_ptr(),
    ]) {
        assert_eq!(gesture, [('b', expected), ('s', expected), ('e', expected)]);
    }
}

#[test]
fn builtins_use_existing_variants_leave_vu_unchanged_and_duplicate_independently() {
    let params = ShirabeParams::default();
    let context = Context::default();
    let setter = ParamSetter {
        raw_context: &context,
    };
    setter.set_parameter(&params.vu_reference, -20.0);
    for (built_in, variant, loudness, tolerance) in [
        (BuiltIn::Spotify, LoudnessTarget::Streaming14, -14.0, None),
        (
            BuiltIn::ApplePodcasts,
            LoudnessTarget::ApplePodcasts,
            -16.0,
            Some(1.0),
        ),
    ] {
        context.0.lock().unwrap().clear();
        built_in.apply(&params, &setter);
        assert_eq!(params.target_spec().preset, variant);
        assert_eq!(params.target_spec().loudness, loudness);
        assert_eq!(params.target_spec().tolerance, tolerance);
        assert_eq!(params.target_spec().true_peak_ceiling, -1.0);
        assert_eq!(params.vu_reference.value(), -20.0);
        assert_eq!(context.0.lock().unwrap().len(), 3);
        let mut copy = built_in.values(&params);
        assert_eq!(copy, Values::current(&params));
        copy.true_peak_dbtp = -4.0;
        copy.apply(&params, &setter);
        assert_eq!(params.target_spec().true_peak_ceiling, -4.0);
        assert_eq!(built_in.values(&params).true_peak_dbtp, -1.0);
    }
}

#[test]
fn youtube_reference_sets_custom_without_editing_vu() {
    let params = ShirabeParams::default();
    let context = Context::default();
    let setter = ParamSetter {
        raw_context: &context,
    };
    setter.set_parameter(&params.vu_reference, -20.0);
    setter.set_parameter(&params.custom_loudness, -24.0);
    setter.set_parameter(&params.custom_tolerance, 2.0);
    setter.set_parameter(&params.custom_true_peak, -3.0);
    context.0.lock().unwrap().clear();

    let preset = BuiltIn::ALL
        .into_iter()
        .find(|preset| preset.name() == "YouTube");
    let preset = preset.expect("YouTube needs a built-in reference");
    preset.apply(&params, &setter);

    let spec = params.target_spec();
    assert_eq!(spec.preset, LoudnessTarget::Custom);
    assert_eq!(spec.loudness, -14.0);
    assert_eq!(spec.tolerance, None);
    assert_eq!(spec.true_peak_ceiling, -1.0);
    assert_eq!(params.vu_reference.value(), -20.0);
    assert_eq!(Values::current(&params), preset.values(&params));
    use nih_plug::prelude::Param;
    let events = context.0.lock().unwrap();
    assert_eq!(events.len(), 12);
    for (gesture, expected) in events.chunks_exact(3).zip([
        params.custom_loudness.as_ptr(),
        params.custom_tolerance.as_ptr(),
        params.custom_true_peak.as_ptr(),
        params.loudness_target.as_ptr(),
    ]) {
        assert_eq!(gesture, [('b', expected), ('s', expected), ('e', expected)]);
    }
}

#[test]
fn catalogue_has_stable_ids_and_official_presets_first() {
    use shirabe_plugin::target_presets::SourceTier::{CommonlyCited, Official};
    let actual: Vec<_> = BuiltIn::ALL
        .into_iter()
        .map(|preset| (preset.id(), preset.tier()))
        .collect();
    assert_eq!(
        actual,
        [
            ("stream14", Official),
            ("applepod", Official),
            ("bbc-podcasts", Official),
            ("niconico-video", Official),
            ("apple-music-stereo", CommonlyCited),
            ("amazon-music-stereo", CommonlyCited),
            ("tidal-stereo", CommonlyCited),
            ("deezer-stereo", CommonlyCited),
            ("youtube-video", CommonlyCited),
            ("twitch-live", CommonlyCited),
        ]
    );
    let ids: std::collections::HashSet<_> = actual.iter().map(|(id, _)| id).collect();
    assert_eq!(ids.len(), actual.len());
}

#[test]
fn catalogue_sources_and_values_are_valid() {
    use nih_plug::prelude::Param;
    use shirabe_plugin::target_presets::SourceTier;
    let params = ShirabeParams::default();
    for preset in BuiltIn::ALL {
        let sources = preset.sources();
        assert!(sources.iter().all(|url| url.starts_with("https://")));
        let domains: std::collections::HashSet<_> = sources
            .iter()
            .map(|url| url.split('/').nth(2).unwrap())
            .collect();
        let minimum = match preset.tier() {
            SourceTier::Official => 1,
            SourceTier::CommonlyCited => 2,
        };
        assert!(domains.len() >= minimum, "{}: {sources:?}", preset.name());
        let values = preset.values(&params);
        for (param, value) in [
            (&params.custom_loudness, values.target_lufs),
            (&params.custom_tolerance, values.tolerance_lu),
            (&params.custom_true_peak, values.true_peak_dbtp),
        ] {
            assert!(value.is_finite());
            assert_eq!(param.preview_plain(param.preview_normalized(value)), value);
        }
    }
}

#[test]
fn preset_jobs_are_scheduled_only_from_editors_not_audio_processing() {
    let plugin = include_str!("../src/lib.rs");
    let editor = include_str!("../src/editor.rs");
    let engine = include_str!("../src/engine.rs");
    let app = include_str!("../../shirabe-app/src/main.rs");
    let capture = include_str!("../../shirabe-app/src/audio.rs");
    assert!(editor.contains("execute_background(PresetJob"));
    assert!(app.contains("FileResult::TargetPresets(request.run())"));
    assert!(!plugin
        .split_once("fn process(")
        .unwrap()
        .1
        .contains("PresetJob"));
    assert!(!engine.contains("target_presets"));
    assert!(!capture.contains("target_presets"));
}
