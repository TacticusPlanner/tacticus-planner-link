//! The tray app's text in the same four languages as the Tacticus Planner web app. The language
//! follows the Windows display language, falling back to English. The endpoint's own error texts
//! stay English: only the web app reads them.

use time::format_description::well_known::Rfc3339;
use time::macros::format_description;
use time::{OffsetDateTime, UtcOffset};

/// A language Link speaks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Language {
    English,
    German,
    French,
    Spanish,
}

impl Language {
    /// Picks the first supported language from the system's preferred locales (BCP 47 tags such as
    /// `de-DE` or `fr`, most preferred first), or English when none is supported.
    pub fn from_locales<I, S>(locales: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: AsRef<str>,
    {
        locales
            .into_iter()
            .find_map(|locale| Self::from_locale(locale.as_ref()))
            .unwrap_or(Self::English)
    }

    fn from_locale(locale: &str) -> Option<Self> {
        let primary = locale.split(['-', '_']).next()?.to_ascii_lowercase();
        match primary.as_str() {
            "en" => Some(Self::English),
            "de" => Some(Self::German),
            "fr" => Some(Self::French),
            "es" => Some(Self::Spanish),
            _ => None,
        }
    }

    /// The tray app's text in this language.
    pub fn texts(self) -> &'static Texts {
        match self {
            Self::English => &EN,
            Self::German => &DE,
            Self::French => &FR,
            Self::Spanish => &ES,
        }
    }
}

/// Every string the tray app shows. `{when}`, `{port}` and `{error}` are filled in by the methods.
pub struct Texts {
    pub open_planner: &'static str,
    pub start_with_windows: &'static str,
    pub check_for_updates: &'static str,
    pub uninstall: &'static str,
    pub quit: &'static str,
    pub game_not_found: &'static str,
    game_file_found_at: &'static str,
    game_file_found: &'static str,
    could_not_start: &'static str,
    version: &'static str,
    game_version: &'static str,
    pub game_version_unknown: &'static str,
    pub first_run_title: &'static str,
    pub first_run_body: &'static str,
    /// The notice when the player starts Link themselves after the first run, or starts it again
    /// while it already runs: Link has no window, so this is the only sign that it is there.
    pub running_body: &'static str,
}

impl Texts {
    /// The tray menu's status line when the game file is there. `when` is already formatted, see
    /// [`local_time_label`].
    pub fn game_file_found(&self, when: Option<&str>, port: u16) -> String {
        match when {
            Some(when) => self
                .game_file_found_at
                .replace("{when}", when)
                .replace("{port}", &port.to_string()),
            None => self.game_file_found.replace("{port}", &port.to_string()),
        }
    }

    /// The tray menu's read-only version line.
    pub fn version(&self, version: &str) -> String {
        self.version.replace("{version}", version)
    }

    /// The tray menu's read-only game version line.
    pub fn game_version(&self, version: &str) -> String {
        self.game_version.replace("{version}", version)
    }

    /// The tray menu's status line when the endpoint could not start.
    pub fn could_not_start(&self, error: &str) -> String {
        self.could_not_start.replace("{error}", error)
    }
}

/// When the game wrote its file, for the tray menu: the local time ("14:03") when that was today,
/// else the local date and time ("2026-12-10 14:03"). `None` when `rfc3339` doesn't parse.
pub fn local_time_label(rfc3339: &str, offset: UtcOffset, now: OffsetDateTime) -> Option<String> {
    let written = OffsetDateTime::parse(rfc3339, &Rfc3339)
        .ok()?
        .to_offset(offset);
    let label = if written.date() == now.to_offset(offset).date() {
        written.format(format_description!("[hour]:[minute]"))
    } else {
        written.format(format_description!("[year]-[month]-[day] [hour]:[minute]"))
    };
    label.ok()
}

/// [`local_time_label`] in this computer's time zone (UTC when Windows doesn't say).
pub fn local_time_label_now(rfc3339: &str) -> Option<String> {
    let offset = UtcOffset::current_local_offset().unwrap_or(UtcOffset::UTC);
    local_time_label(rfc3339, offset, OffsetDateTime::now_utc())
}

static EN: Texts = Texts {
    open_planner: "Open Tacticus Planner",
    start_with_windows: "Start with Windows",
    check_for_updates: "Check for updates",
    uninstall: "Uninstall",
    quit: "Quit",
    game_not_found: "Tacticus not found on this PC",
    game_file_found_at: "Game file saved: {when} · port {port}",
    game_file_found: "Game file found · port {port}",
    could_not_start: "Link could not start: {error}",
    version: "Link version {version}",
    game_version: "Game version {version}",
    game_version_unknown: "Game version: unknown",
    first_run_title: "Tacticus Planner Link is running",
    first_run_body: "It lives in the system tray and will start with Windows, so Tacticus Planner \
can find it when you sync. To turn that off, right-click the tray icon and untick Start with Windows.",
    running_body: "It's in the system tray. If you don't see its icon, click the ^ arrow next to the clock.",
};

static DE: Texts = Texts {
    open_planner: "Tacticus Planner öffnen",
    start_with_windows: "Mit Windows starten",
    check_for_updates: "Nach Updates suchen",
    uninstall: "Deinstallieren",
    quit: "Beenden",
    game_not_found: "Tacticus wurde auf diesem PC nicht gefunden",
    game_file_found_at: "Spieldatei gespeichert: {when} · Port {port}",
    game_file_found: "Spieldatei gefunden · Port {port}",
    could_not_start: "Link konnte nicht starten: {error}",
    version: "Link-Version {version}",
    game_version: "Spielversion {version}",
    game_version_unknown: "Spielversion: unbekannt",
    first_run_title: "Tacticus Planner Link läuft",
    first_run_body: "Link sitzt im Infobereich der Taskleiste und startet mit Windows, damit \
Tacticus Planner es beim Synchronisieren findet. Zum Abschalten klicke mit der rechten Maustaste auf \
das Symbol und entferne den Haken bei Mit Windows starten.",
    running_body: "Link sitzt im Infobereich der Taskleiste. Siehst du das Symbol nicht, klicke auf den Pfeil ^ neben der Uhr.",
};

static FR: Texts = Texts {
    open_planner: "Ouvrir Tacticus Planner",
    start_with_windows: "Lancer avec Windows",
    check_for_updates: "Rechercher des mises à jour",
    uninstall: "Désinstaller",
    quit: "Quitter",
    game_not_found: "Tacticus est introuvable sur ce PC",
    game_file_found_at: "Fichier du jeu enregistré : {when} · port {port}",
    game_file_found: "Fichier du jeu trouvé · port {port}",
    could_not_start: "Link n'a pas pu démarrer : {error}",
    version: "Version de Link {version}",
    game_version: "Version du jeu {version}",
    game_version_unknown: "Version du jeu : inconnue",
    first_run_title: "Tacticus Planner Link est lancé",
    first_run_body: "Link se trouve dans la zone de notification et se lancera avec Windows, pour \
que Tacticus Planner le trouve quand tu synchronises. Pour désactiver cela, fais un clic droit sur \
l'icône et décoche Lancer avec Windows.",
    running_body: "Link se trouve dans la zone de notification. Si tu ne vois pas son icône, clique sur la flèche ^ à côté de l'horloge.",
};

static ES: Texts = Texts {
    open_planner: "Abrir Tacticus Planner",
    start_with_windows: "Iniciar con Windows",
    check_for_updates: "Buscar actualizaciones",
    uninstall: "Desinstalar",
    quit: "Salir",
    game_not_found: "No se encontró Tacticus en este PC",
    game_file_found_at: "Archivo del juego guardado: {when} · puerto {port}",
    game_file_found: "Archivo del juego encontrado · puerto {port}",
    could_not_start: "Link no pudo iniciarse: {error}",
    version: "Versión de Link {version}",
    game_version: "Versión del juego {version}",
    game_version_unknown: "Versión del juego: desconocida",
    first_run_title: "Tacticus Planner Link se está ejecutando",
    first_run_body: "Link está en la bandeja del sistema y se iniciará con Windows, para que \
Tacticus Planner lo encuentre cuando sincronices. Para desactivarlo, haz clic derecho en el icono y \
desmarca Iniciar con Windows.",
    running_body: "Link está en la bandeja del sistema. Si no ves su icono, haz clic en la flecha ^ junto al reloj.",
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn picks_the_first_supported_system_language() {
        assert_eq!(Language::from_locales(["de-DE"]), Language::German);
        assert_eq!(Language::from_locales(["fr-CA", "en-US"]), Language::French);
        assert_eq!(Language::from_locales(["es_MX"]), Language::Spanish);
        assert_eq!(Language::from_locales(["uk-UA", "de-AT"]), Language::German);
        assert_eq!(Language::from_locales(["EN-gb"]), Language::English);
    }

    #[test]
    fn falls_back_to_english() {
        assert_eq!(
            Language::from_locales(["uk-UA", "pl-PL"]),
            Language::English
        );
        assert_eq!(
            Language::from_locales(Vec::<String>::new()),
            Language::English
        );
        assert_eq!(Language::from_locales([""]), Language::English);
    }

    #[test]
    fn fills_in_the_placeholders() {
        let texts = Language::German.texts();
        assert_eq!(
            texts.game_file_found(Some("14:03"), 47823),
            "Spieldatei gespeichert: 14:03 · Port 47823"
        );
        assert_eq!(
            texts.game_file_found(None, 47824),
            "Spieldatei gefunden · Port 47824"
        );
        assert_eq!(
            Language::French.texts().could_not_start("no free port"),
            "Link n'a pas pu démarrer : no free port"
        );
    }

    #[test]
    fn labels_the_write_time_in_local_time() {
        use time::macros::{datetime, offset};

        let kyiv = offset!(+2);
        let now = datetime!(2026-12-11 12:30 UTC);
        // Today in Kyiv: time only, shifted from UTC.
        assert_eq!(
            local_time_label("2026-12-11T12:03:41.0808409Z", kyiv, now).as_deref(),
            Some("14:03")
        );
        // Yesterday: date and time.
        assert_eq!(
            local_time_label("2026-12-10T08:00:00Z", kyiv, now).as_deref(),
            Some("2026-12-10 10:00")
        );
        // 23:30 UTC on Dec 10 is already Dec 11 in Kyiv.
        assert_eq!(
            local_time_label("2026-12-10T23:30:00Z", kyiv, now).as_deref(),
            Some("01:30")
        );
        assert_eq!(local_time_label("not a time", kyiv, now), None);
    }

    #[test]
    fn every_language_has_every_text() {
        for language in [
            Language::English,
            Language::German,
            Language::French,
            Language::Spanish,
        ] {
            let texts = language.texts();
            for text in [
                texts.open_planner,
                texts.start_with_windows,
                texts.check_for_updates,
                texts.game_version_unknown,
                texts.uninstall,
                texts.quit,
                texts.game_not_found,
                texts.first_run_title,
                texts.first_run_body,
                texts.running_body,
            ] {
                assert!(!text.trim().is_empty(), "{language:?}");
            }
            assert!(texts.game_file_found_at.contains("{when}"), "{language:?}");
            assert!(texts.game_file_found_at.contains("{port}"), "{language:?}");
            assert!(texts.game_file_found.contains("{port}"), "{language:?}");
            assert!(texts.could_not_start.contains("{error}"), "{language:?}");
            assert_eq!(
                texts.version("0.1.1").matches("0.1.1").count(),
                1,
                "{language:?}"
            );
            // The notice names the menu item, so the two must match.
            assert!(
                texts.first_run_body.contains(texts.start_with_windows),
                "{language:?}"
            );
        }
    }
}
