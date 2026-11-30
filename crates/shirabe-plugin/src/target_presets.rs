//! User-level target presets, independent of the editor's project state.

use std::collections::HashSet;
use std::fs::{self, File, OpenOptions};
use std::io::{self, Read, Write};
use std::path::PathBuf;

use fs2::FileExt;
use nih_plug::prelude::{FloatParam, Param, ParamSetter};
use serde::{Deserialize, Serialize};

use crate::{config::replace_file, params::LoudnessTarget, ShirabeParams};

const VERSION: u32 = 1;
const MAX_BYTES: u64 = 512 * 1024;
const MAX_PRESETS: usize = 128;
pub(crate) const MAX_NAME: usize = 64;
pub(crate) const MAX_NOTE: usize = 256;

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Values {
    pub target_lufs: f32,
    pub tolerance_lu: f32,
    pub true_peak_dbtp: f32,
    pub vu_reference_dbfs: f32,
}

impl Values {
    pub fn current(params: &ShirabeParams) -> Self {
        let target = params.target_spec();
        Self {
            target_lufs: target.loudness,
            tolerance_lu: target.tolerance.unwrap_or(0.0),
            true_peak_dbtp: target.true_peak_ceiling,
            vu_reference_dbfs: params.vu_reference.value(),
        }
    }

    /// Apply a user preset with host-visible parameter edit gestures.
    pub fn apply(mut self, params: &ShirabeParams, setter: &ParamSetter) {
        if self.normalize(params).is_err() {
            return;
        }
        self.apply_custom(params, setter, true);
    }

    fn apply_custom(self, params: &ShirabeParams, setter: &ParamSetter, include_vu: bool) {
        set(setter, &params.custom_loudness, self.target_lufs);
        set(setter, &params.custom_tolerance, self.tolerance_lu);
        set(setter, &params.custom_true_peak, self.true_peak_dbtp);
        if include_vu {
            set(setter, &params.vu_reference, self.vu_reference_dbfs);
        }
        set(setter, &params.loudness_target, LoudnessTarget::Custom);
    }

    fn normalize(&mut self, params: &ShirabeParams) -> Result<(), Error> {
        let normalize = |value: &mut f32, param: &FloatParam| {
            if !value.is_finite() {
                return Err(Error::InvalidValues);
            }
            *value = param.preview_plain(param.preview_normalized(*value));
            Ok(())
        };
        normalize(&mut self.target_lufs, &params.custom_loudness)?;
        normalize(&mut self.tolerance_lu, &params.custom_tolerance)?;
        normalize(&mut self.true_peak_dbtp, &params.custom_true_peak)?;
        normalize(&mut self.vu_reference_dbfs, &params.vu_reference)
    }
}

fn set<P: Param>(setter: &ParamSetter, param: &P, value: P::Plain) {
    setter.begin_set_parameter(param);
    setter.set_parameter(param, value);
    setter.end_set_parameter(param);
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SourceTier {
    Official,
    CommonlyCited,
}

/// Built-ins are catalogue entries, not additional values of the host parameter enum.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BuiltIn {
    Spotify,
    ApplePodcasts,
    BbcPodcasts,
    NiconicoVideo,
    AppleMusic,
    AmazonMusic,
    Tidal,
    Deezer,
    YouTube,
    TwitchLive,
}

#[derive(Clone, Copy)]
enum Target {
    Fixed(LoudnessTarget),
    Custom {
        loudness: f32,
        tolerance: Option<f32>,
        true_peak: Option<f32>,
    },
}

const fn reference(loudness: f32, true_peak: Option<f32>) -> Target {
    Target::Custom {
        loudness,
        tolerance: None,
        true_peak,
    }
}

struct Entry {
    id: &'static str,
    name: &'static str,
    tier: SourceTier,
    target: Target,
    sources: &'static [&'static str],
}

const MURTAGH: &str = "https://danmurtagh.com/lufs-loudness-standards";
const MASTERINGBOX: &str = "https://www.masteringbox.com/fr/learn/mastering-for-streaming";
const SAGE: &str =
    "https://www.sageaudio.com/articles/mastering-for-streaming-platform-loudness-and-normalization-explained";

impl BuiltIn {
    pub const ALL: [Self; 10] = [
        Self::Spotify,
        Self::ApplePodcasts,
        Self::BbcPodcasts,
        Self::NiconicoVideo,
        Self::AppleMusic,
        Self::AmazonMusic,
        Self::Tidal,
        Self::Deezer,
        Self::YouTube,
        Self::TwitchLive,
    ];

    fn entry(self) -> Entry {
        use SourceTier::{CommonlyCited, Official};
        match self {
            Self::Spotify => Entry {
                id: "stream14",
                name: "Spotify",
                tier: Official,
                target: Target::Fixed(LoudnessTarget::Streaming14),
                sources: &["https://support.spotify.com/us/artists/article/loudness-normalization"],
            },
            Self::ApplePodcasts => Entry {
                id: "applepod",
                name: "Apple Podcasts",
                tier: Official,
                target: Target::Fixed(LoudnessTarget::ApplePodcasts),
                sources: &["https://podcasters.apple.com/support/893-audio-requirements"],
            },
            Self::BbcPodcasts => Entry {
                id: "bbc-podcasts",
                name: "BBC Podcasts",
                tier: Official,
                target: reference(-18.0, Some(-2.0)),
                sources: &[
                    "https://bbc.co.uk/blogs/internet/entries/b4532933-cc34-454f-a7b9-61bd5fe9bd7e",
                ],
            },
            Self::NiconicoVideo => Entry {
                id: "niconico-video",
                name: "niconico Video",
                tier: Official,
                target: reference(-15.0, None),
                sources: &["https://ch.nicovideo.jp/nicotalk/blomaga/ar1848078"],
            },
            Self::AppleMusic => Entry {
                id: "apple-music-stereo",
                name: "Apple Music (Sound Check)",
                tier: CommonlyCited,
                target: reference(-16.0, Some(-1.0)),
                sources: &[MURTAGH, MASTERINGBOX],
            },
            Self::AmazonMusic => Entry {
                id: "amazon-music-stereo",
                name: "Amazon Music",
                tier: CommonlyCited,
                target: reference(-14.0, Some(-2.0)),
                sources: &[MURTAGH, MASTERINGBOX, SAGE],
            },
            Self::Tidal => Entry {
                id: "tidal-stereo",
                name: "TIDAL",
                tier: CommonlyCited,
                target: reference(-14.0, Some(-1.0)),
                sources: &[MURTAGH, MASTERINGBOX],
            },
            Self::Deezer => Entry {
                id: "deezer-stereo",
                name: "Deezer",
                tier: CommonlyCited,
                target: reference(-15.0, Some(-1.0)),
                sources: &[MURTAGH, MASTERINGBOX],
            },
            Self::YouTube => Entry {
                id: "youtube-video",
                name: "YouTube",
                tier: CommonlyCited,
                target: reference(-14.0, Some(-1.0)),
                sources: &[MURTAGH, MASTERINGBOX],
            },
            Self::TwitchLive => Entry {
                id: "twitch-live",
                name: "Twitch Live",
                tier: CommonlyCited,
                target: reference(-14.0, Some(-1.0)),
                sources: &[
                    MURTAGH,
                    "https://patchd.studio/learn/lufs-targets-for-streaming-and-podcasts",
                ],
            },
        }
    }

    pub fn id(self) -> &'static str {
        self.entry().id
    }

    pub fn name(self) -> &'static str {
        self.entry().name
    }

    pub fn tier(self) -> SourceTier {
        self.entry().tier
    }

    pub fn sources(self) -> &'static [&'static str] {
        self.entry().sources
    }

    pub fn true_peak_ceiling(self) -> Option<f32> {
        match self.entry().target {
            Target::Fixed(target) => Some(target.true_peak_ceiling()),
            Target::Custom { true_peak, .. } => true_peak,
        }
    }

    pub fn apply(self, params: &ShirabeParams, setter: &ParamSetter) {
        match self.entry().target {
            Target::Fixed(target) => set(setter, &params.loudness_target, target),
            Target::Custom { .. } => self.values(params).apply_custom(params, setter, false),
        }
    }

    /// For duplication: take the VU reference from the editor, not the platform.
    pub fn values(self, params: &ShirabeParams) -> Values {
        let (target_lufs, tolerance) = match self.entry().target {
            Target::Fixed(target) => (target.loudness(), target.tolerance()),
            Target::Custom {
                loudness,
                tolerance,
                ..
            } => (loudness, tolerance),
        };
        Values {
            target_lufs,
            tolerance_lu: tolerance.unwrap_or(0.0),
            // Custom requires a threshold. Without a cited limit, warn at full scale only.
            true_peak_dbtp: self.true_peak_ceiling().unwrap_or(0.0),
            vu_reference_dbfs: params.vu_reference.value(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Preset {
    pub name: String,
    #[serde(flatten)]
    pub values: Values,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
}

#[derive(Serialize, Deserialize)]
struct Document {
    version: u32,
    presets: Vec<Preset>,
}

pub enum Change {
    Save(Preset),
    Overwrite {
        previous: Preset,
        replacement: Preset,
    },
    Rename {
        previous: Preset,
        name: String,
    },
    Delete(Preset),
}

#[derive(Debug)]
pub enum Error {
    Io(io::Error),
    Json(serde_json::Error),
    Corrupt(PathBuf),
    Unavailable,
    Version(u32),
    InvalidName,
    InvalidValues,
    InvalidNote,
    Duplicate,
    Limit,
    Stale,
}

impl From<io::Error> for Error {
    fn from(error: io::Error) -> Self {
        Self::Io(error)
    }
}

impl From<serde_json::Error> for Error {
    fn from(error: serde_json::Error) -> Self {
        Self::Json(error)
    }
}

pub struct Store(PathBuf);

impl Store {
    fn validate(presets: &mut [Preset]) -> Result<(), Error> {
        if presets.len() > MAX_PRESETS {
            return Err(Error::Limit);
        }
        let params = ShirabeParams::default();
        let mut names = HashSet::new();
        for preset in presets {
            preset.name = preset.name.trim().to_owned();
            if preset.name.is_empty()
                || preset.name.chars().count() > MAX_NAME
                || preset.name.chars().any(char::is_control)
            {
                return Err(Error::InvalidName);
            }
            if !names.insert(&preset.name) {
                return Err(Error::Duplicate);
            }
            if preset
                .note
                .as_ref()
                .is_some_and(|note| note.chars().count() > MAX_NOTE)
            {
                return Err(Error::InvalidNote);
            }
            preset.values.normalize(&params)?;
        }
        Ok(())
    }

    pub fn new(path: PathBuf) -> Self {
        Self(path)
    }

    pub fn read(&self) -> Result<Vec<Preset>, Error> {
        let file = match fs::symlink_metadata(&self.0) {
            Ok(metadata) if metadata.is_file() => File::open(&self.0)?,
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
            Err(error) => return Err(error.into()),
            Ok(_) => {
                return Err(
                    io::Error::new(io::ErrorKind::InvalidInput, "not a regular file").into(),
                )
            }
        };
        let mut bytes = Vec::new();
        if !file.metadata()?.is_file() {
            return Err(io::Error::new(io::ErrorKind::InvalidInput, "not a regular file").into());
        }
        file.take(MAX_BYTES + 1).read_to_end(&mut bytes)?;
        if bytes.len() as u64 > MAX_BYTES {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "target preset file is too large",
            )
            .into());
        }
        #[derive(Deserialize)]
        struct Header {
            version: u32,
        }
        let document = (|| {
            let header: Header = serde_json::from_slice(&bytes)?;
            if header.version != VERSION {
                return Err(Error::Version(header.version));
            }
            let mut presets = serde_json::from_slice::<Document>(&bytes)?.presets;
            Self::validate(&mut presets)?;
            Ok(presets)
        })();
        if document.is_err() && !matches!(document, Err(Error::Version(_))) {
            return Err(Error::Corrupt(self.backup(&bytes)?));
        }
        document
    }

    fn backup(&self, bytes: &[u8]) -> io::Result<PathBuf> {
        for i in 0..128 {
            let backup = if i == 0 {
                self.0.with_extension("json.corrupt")
            } else {
                self.0.with_extension(format!("json.corrupt.{i}"))
            };
            match File::create_new(&backup) {
                Ok(mut file) => {
                    if let Err(error) = file.write_all(bytes).and_then(|()| file.sync_all()) {
                        drop(file);
                        let _ = fs::remove_file(&backup);
                        return Err(error);
                    }
                    return Ok(backup);
                }
                Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {
                    if let Ok(metadata) = fs::symlink_metadata(&backup) {
                        if metadata.is_file() && metadata.len() == bytes.len() as u64 {
                            let mut previous = Vec::new();
                            if File::open(&backup)?
                                .take(MAX_BYTES + 1)
                                .read_to_end(&mut previous)
                                .is_ok()
                                && previous == bytes
                            {
                                return Ok(backup);
                            }
                        }
                    }
                }
                Err(error) => return Err(error),
            }
        }
        Err(io::Error::new(
            io::ErrorKind::AlreadyExists,
            "no available corrupt target preset backup name",
        ))
    }

    fn position(presets: &[Preset], previous: &Preset) -> Result<usize, Error> {
        presets
            .iter()
            .position(|preset| preset == previous)
            .ok_or(Error::Stale)
    }

    pub fn change(&self, change: Change) -> Result<Vec<Preset>, Error> {
        let dir = self
            .0
            .parent()
            .filter(|dir| !dir.as_os_str().is_empty())
            .unwrap_or_else(|| std::path::Path::new("."));
        fs::create_dir_all(dir)?;
        // Lock a stable sibling, not the inode that gets replaced by rename.
        let lock_path = self.0.with_extension("json.lock");
        match fs::symlink_metadata(&lock_path) {
            Ok(metadata) if !metadata.is_file() => {
                return Err(
                    io::Error::new(io::ErrorKind::InvalidInput, "not a regular lock file").into(),
                )
            }
            Err(error) if error.kind() != io::ErrorKind::NotFound => return Err(error.into()),
            _ => {}
        }
        let lock = OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .open(lock_path)?;
        FileExt::lock_exclusive(&lock)?;
        let mut presets = self.read()?;
        match change {
            Change::Save(preset) => presets.push(preset),
            Change::Overwrite {
                previous,
                mut replacement,
            } => {
                replacement.name.clone_from(&previous.name);
                let index = Self::position(&presets, &previous)?;
                presets[index] = replacement;
            }
            Change::Rename { previous, name } => {
                let index = Self::position(&presets, &previous)?;
                presets[index].name = name;
            }
            Change::Delete(previous) => {
                presets.remove(Self::position(&presets, &previous)?);
            }
        }
        Self::validate(&mut presets)?;
        let document = Document {
            version: VERSION,
            presets,
        };
        replace_file(dir, &self.0, &serde_json::to_vec_pretty(&document)?)?;
        Ok(document.presets)
    }
}

/// Work requested by an editor; this contains no parameter or GUI references.
#[doc(hidden)]
pub enum Request {
    Read,
    Load(String),
    Change(Change),
}

#[doc(hidden)]
pub struct Response {
    pub(crate) presets: Vec<Preset>,
    pub(crate) applied: Option<Values>,
    pub(crate) changed: bool,
}

impl Request {
    pub fn run(self) -> Result<Response, Error> {
        let dir = crate::config::config_dir().ok_or(Error::Unavailable)?;
        let store = Store::new(dir.join("target-presets.json"));
        let (presets, applied, changed) = match self {
            Self::Read => (store.read()?, None, false),
            Self::Load(name) => {
                let presets = store.read()?;
                let values = presets
                    .iter()
                    .find(|preset| preset.name == name)
                    .ok_or(Error::Stale)?
                    .values;
                (presets, Some(values), false)
            }
            Self::Change(change) => (store.change(change)?, None, true),
        };
        Ok(Response {
            presets,
            applied,
            changed,
        })
    }
}
