//! Link installed from the Microsoft Store runs from an MSIX package. Windows then keeps the app's
//! registry writes private, so the Run entry that starts the installer build with Windows does
//! nothing: the package declares a startup task instead (store/AppxManifest.xml). Notifications,
//! updates and uninstalling also go through the package.

use std::thread;

use windows::core::{Result, HSTRING};
use windows::ApplicationModel::Activation::ActivationKind;
use windows::ApplicationModel::{AppInstance, Package, StartupTask, StartupTaskState};
use windows::UI::Notifications::{ToastNotification, ToastNotificationManager, ToastTemplateType};

/// The `TaskId` in store/AppxManifest.xml.
const STARTUP_TASK_ID: &str = "StartWithWindows";
/// The Store page that lists and installs app updates.
pub const UPDATES_URL: &str = "ms-windows-store://downloadsandupdates";
/// Where the player turns a startup app back on after turning it off in Windows itself.
pub const STARTUP_SETTINGS_URL: &str = "ms-settings:startupapps";

/// The package this process runs from.
pub struct StorePackage {
    family_name: String,
}

impl StorePackage {
    /// `None` for the installer build and `cargo run`, which have no package.
    pub fn current() -> Option<Self> {
        let family_name = Package::Current().ok()?.Id().ok()?.FamilyName().ok()?;
        Some(Self {
            family_name: family_name.to_string(),
        })
    }

    /// Whether Windows started Link at sign-in, rather than the player.
    pub fn started_by_windows(&self) -> bool {
        AppInstance::GetActivatedEventArgs()
            .and_then(|args| args.Kind())
            .is_ok_and(|kind| kind == ActivationKind::StartupTask)
    }

    pub fn starts_with_windows(&self) -> bool {
        startup_task(|task| task.State()).is_ok_and(is_enabled)
    }

    /// Returns whether Windows accepted the change. It refuses to turn the task back on once the
    /// player has turned it off in Task Manager or Settings.
    pub fn set_starts_with_windows(&self, on: bool) -> bool {
        startup_task(move |task| {
            if on {
                task.RequestEnableAsync()?.join()
            } else {
                task.Disable()?;
                task.State()
            }
        })
        .is_ok_and(|state| is_enabled(state) == on)
    }

    /// Link's own page in Windows Settings, which has the Uninstall button.
    pub fn settings_url(&self) -> String {
        format!("ms-settings:appsfeatures-app?{}", self.family_name)
    }

    /// Shows a Windows notification under the package's own name and icon.
    pub fn notify(&self, title: &str, body: &str) -> Result<()> {
        let xml = ToastNotificationManager::GetTemplateContent(ToastTemplateType::ToastText02)?;
        let texts = xml.GetElementsByTagName(&HSTRING::from("text"))?;
        for (index, text) in [title, body].into_iter().enumerate() {
            let node = xml.CreateTextNode(&HSTRING::from(text))?;
            texts.Item(index as u32)?.AppendChild(&node)?;
        }
        let toast = ToastNotification::CreateToastNotification(&xml)?;
        ToastNotificationManager::CreateToastNotifier()?.Show(&toast)
    }
}

fn is_enabled(state: StartupTaskState) -> bool {
    matches!(
        state,
        StartupTaskState::Enabled | StartupTaskState::EnabledByPolicy
    )
}

/// Runs `action` on the startup task, on a thread of its own: waiting for an async Windows call
/// would block the tray's message loop, which that call may need.
fn startup_task(
    action: impl FnOnce(StartupTask) -> Result<StartupTaskState> + Send + 'static,
) -> Result<StartupTaskState> {
    thread::spawn(move || action(StartupTask::GetAsync(&HSTRING::from(STARTUP_TASK_ID))?.join()?))
        .join()
        .expect("the startup task thread panicked")
}
