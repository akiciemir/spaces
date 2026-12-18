use crate::config::Language;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Text {
    Pause,
    Resume,
    OpenConfig,
    OpenLogs,
    Reload,
    Quit,
    Paused,
    ConfigError,
    Error,
    Unsupported,
    OneDrive,
    OldFolder,
}

pub const ALL: [Text; 12] = [
    Text::Pause,
    Text::Resume,
    Text::OpenConfig,
    Text::OpenLogs,
    Text::Reload,
    Text::Quit,
    Text::Paused,
    Text::ConfigError,
    Text::Error,
    Text::Unsupported,
    Text::OneDrive,
    Text::OldFolder,
];

pub fn turkish(lang: Language) -> bool {
    match lang {
        Language::Tr => true,
        Language::En => false,
        Language::Auto => {
            // LANG_TURKISH is 0x1f in the low 10 bits of the UI language id.
            let id = unsafe { windows_sys::Win32::Globalization::GetUserDefaultUILanguage() };
            id & 0x3ff == 0x1f
        }
    }
}

pub fn text(tr: bool, t: Text) -> &'static str {
    match (t, tr) {
        (Text::Pause, false) => "Pause",
        (Text::Pause, true) => "Duraklat",
        (Text::Resume, false) => "Resume",
        (Text::Resume, true) => "Devam et",
        (Text::OpenConfig, false) => "Open config",
        (Text::OpenConfig, true) => "Config'i aç",
        (Text::OpenLogs, false) => "Open log",
        (Text::OpenLogs, true) => "Log'u aç",
        (Text::Reload, false) => "Reload",
        (Text::Reload, true) => "Yeniden yükle",
        (Text::Quit, false) => "Quit Spaces",
        (Text::Quit, true) => "Spaces'tan çık",
        (Text::Paused, false) => "paused",
        (Text::Paused, true) => "duraklatıldı",
        (Text::ConfigError, false) => "Spaces: config error",
        (Text::ConfigError, true) => "Spaces: config hatası",
        (Text::Error, false) => "Spaces",
        (Text::Error, true) => "Spaces uyarısı",
        (Text::Unsupported, false) => {
            "Unsupported Windows build: Spaces cannot reach virtual desktops. Win+1…9 go back to \
             Windows and the Desktop folder is restored."
        }
        (Text::Unsupported, true) => {
            "Desteklenmeyen Windows sürümü: Spaces sanal masaüstlerine erişemiyor. Win+1…9 \
             Windows'a geri döndü, Masaüstü klasörü geri yüklendi."
        }
        (Text::OneDrive, false) => {
            "The Desktop is in OneDrive, so per-space desktop folders are off. Wallpaper and \
             Desklet still change."
        }
        (Text::OneDrive, true) => {
            "Masaüstü OneDrive'da olduğu için alan başına masaüstü klasörü kapalı. Duvar kâğıdı \
             ve Desklet değişmeye devam ediyor."
        }
        (Text::OldFolder, false) => {
            "A space's desktop folder changed. Nothing was moved; old folder:"
        }
        (Text::OldFolder, true) => {
            "Bir alanın masaüstü klasörü değişti. Hiçbir şey taşınmadı; eski klasör:"
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn i18n_has_tr_and_en_for_every_text() {
        for t in ALL {
            assert!(
                !text(false, t).is_empty() && !text(true, t).is_empty(),
                "{t:?}"
            );
            assert_ne!(text(false, t), text(true, t), "{t:?}");
        }
        assert_eq!(ALL.len(), 12);
    }

    #[test]
    fn english_and_turkish() {
        assert_eq!(text(false, Text::Pause), "Pause");
        assert_eq!(text(true, Text::Pause), "Duraklat");
        assert!(turkish(Language::Tr) && !turkish(Language::En));
    }
}
