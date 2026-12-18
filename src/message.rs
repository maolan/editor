use std::path::PathBuf;
use std::sync::Arc;

use maolan_widgets::iced::window;

use crate::devices::{AudioDeviceOption, AudioEngineOption};
use crate::dialogs::{ExportBitDepth, ExportFormat, ExportSampleRate};
use crate::document::AudioDocument;
use crate::edits::AudioEditAction;

#[cfg(feature = "standalone")]
pub(crate) type StandaloneOpenResult = maolan_engine::client::Client;
#[cfg(not(feature = "standalone"))]
pub(crate) type StandaloneOpenResult = ();

#[derive(Debug, Clone)]
pub enum Message {
    None,
    StartupBackendSelected(AudioEngineOption),
    StartupOutputDeviceSelected(AudioDeviceOption),
    StartupInputDeviceSelected(AudioDeviceOption),
    StartupSampleRateSelected(i32),
    StartupBitsSelected(usize),
    StartupPeriodFramesSelected(usize),
    StartupNPeriodsSelected(usize),
    StartupExclusiveToggled(bool),
    StartupSyncModeToggled(bool),
    StartupOpen,
    StartupOpened(Result<StandaloneOpenResult, String>),
    Vst3PluginsLoaded,
    Vst3PluginsUnavailable,
    ClapPluginsLoaded,
    ClapPluginsUnavailable,
    #[cfg(unix)]
    Lv2PluginsLoaded,
    #[cfg(unix)]
    Lv2PluginsUnavailable,
    Open,
    Close,
    Save,
    SaveAs,
    Play,
    Stop,
    TogglePlayback,
    ToggleLoop,
    RewindToStart,
    GoToEnd,
    JumpToNextZeroCrossing,
    PlaybackTick,
    SelectionStart(f32),
    SelectionDrag(f32),
    SelectionFinish(f32),
    SelectionStartInput(String),
    SelectionEndInput(String),
    SelectionResize(f32),
    SelectionXfade(f32, f32),
    PlayheadMoved(f32),
    WaveformZoom {
        delta_y: f32,
        cursor_ratio: f32,
        viewport_width: f32,
    },
    WaveformScroll(f32),
    SelectAll,
    SelectMarkerRegion(f32),
    StandalonePlaybackStarted(Result<(), String>),
    StandalonePlaybackStopped(Result<(), String>),
    FadeIn,
    FadeOut,
    IncreaseVolume,
    DecreaseVolume,
    Reverse,
    EditAction(AudioEditAction),
    Undo,
    Redo,
    DeleteSelection,
    CutSelection,
    CopySelection,
    PasteSelection,
    TrimSelection,
    NormalizeSelection,
    ToggleSnapToZeroCrossing,
    OpenPath(PathBuf),
    OpenAudio(AudioBuffer),
    OpenClip {
        path: PathBuf,
        offset: usize,
        length: usize,
        timeline_start: Option<usize>,
    },
    FileOpened(Option<PathBuf>),
    DocumentLoadProgress {
        progress: f32,
        status: String,
    },
    DocumentLoaded(Result<AudioDocument, String>),
    EngineDocumentPrepared(Result<(), String>),
    FileSaved(Option<PathBuf>),
    DocumentSaved(Result<PathBuf, String>),
    WindowCloseRequested(window::Id),
    CloseDialogResult(window::Id, rfd::MessageDialogResult),
    MarkerCreateDialog {
        sample: usize,
    },
    MarkerNameInput(String),
    MarkerNameConfirm,
    MarkerNameCancel,
    MarkerDelete {
        sample: usize,
    },
    DetectMarkersDialog,
    DetectMarkersThresholdInput(String),
    DetectMarkersSilenceSamplesInput(String),
    DetectMarkersConfirm,
    DetectMarkersCancel,
    ExportMarkersDialog,
    ExportMarkersDirectorySelected(Option<PathBuf>),
    ExportMarkersFormatSelected(ExportFormat),
    ExportMarkersBitDepthSelected(ExportBitDepth),
    ExportMarkersSampleRateSelected(ExportSampleRate),
    ExportMarkersConfirm,
    ExportMarkersCancel,
    ExportMarkersFinished(Result<usize, String>),
    PreferencesDialog,
    PreferencesOutputDeviceSelected(AudioDeviceOption),
    PreferencesInputDeviceSelected(AudioDeviceOption),
    PreferencesSave,
    PreferencesCancel,
}

pub fn message_edits_document(message: &Message) -> bool {
    matches!(
        message,
        Message::FadeIn
            | Message::FadeOut
            | Message::IncreaseVolume
            | Message::DecreaseVolume
            | Message::Reverse
            | Message::EditAction(_)
            | Message::Undo
            | Message::Redo
            | Message::DeleteSelection
            | Message::CutSelection
            | Message::PasteSelection
            | Message::TrimSelection
            | Message::NormalizeSelection
            | Message::MarkerNameConfirm
            | Message::MarkerDelete { .. }
            | Message::DetectMarkersConfirm
    )
}

#[derive(Debug, Clone)]
pub struct AudioBuffer {
    pub name: String,
    pub samples: Arc<Vec<f32>>,
    pub channels: usize,
    pub sample_rate: u32,
}

impl AudioBuffer {
    pub fn new(
        name: impl Into<String>,
        samples: impl Into<Arc<Vec<f32>>>,
        channels: usize,
        sample_rate: u32,
    ) -> Self {
        Self {
            name: name.into(),
            samples: samples.into(),
            channels,
            sample_rate,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn select_all_does_not_edit_document() {
        assert!(!message_edits_document(&Message::SelectAll));
    }

    #[test]
    fn selection_editing_messages_edit_document() {
        assert!(message_edits_document(&Message::CutSelection));
        assert!(message_edits_document(&Message::TrimSelection));
    }
}
