//! Repository-selected identity. An upstream build retains its original namespaces.
macro_rules! identity {
    ($($name:ident: $upstream:literal => $fork:literal),* $(,)?) => {$ (
        pub const $name: &str = if cfg!(horizon_fork_launcher) { $fork } else { $upstream };
    )*};
}
identity! {
    VERSION_PREFIX: "ember-launcher " => "ember-launcher ",
    DESKTOP_ENTRY: "ember-launcher.desktop" => "com.ember.launcher.desktop",
    WINDOW_TITLE: "Ember Launcher" => "Ember Launcher",
    QUIT_LABEL: "Quit Ember Launcher" => "Quit Ember Launcher",
    DISPLAY_NAME: "Ember Launcher" => "Ember Launcher",
    EXECUTABLE: "ember-launcher" => "ember-launcher",
    WINDOWS_EXECUTABLE: "ember-launcher.exe" => "ember-launcher.exe",
    WINDOWS_EXECUTABLE_PREFIX: "ember-launcher.exe." => "ember-launcher.exe.",
    APP_ID: "com.ember.launcher" => "com.ember.launcher",
    KEYCHAIN_SERVICE: "com.ember.launcher" => "com.ember.launcher",
    LOCATION_FOLDER: "ember-launcher-location" => "ember-launcher-location",
    LAUNCHER_FOLDER: "ember-launcher" => "ember-launcher",
    GAME_FOLDER: "ember" => "ember",
    PUBLISHER: "Ember Launcher" => "Ember Launcher",
    UNINSTALL_KEY: "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\EmberLauncher" => "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\EmberLauncher",
    INSTALL_KEY: "Software\\Ember\\Launcher" => "Software\\Ember\\Launcher",
    REGISTRY_PARENT: "Software\\Ember" => "Software\\Ember",
    UNINSTALL_PREFIX: "ember-launcher-uninstall-" => "ember-launcher-uninstall-",
    SETUP_PREFIX: "ember-launcher-setup" => "ember-launcher-setup",
    PROCESS_FILTER: "IMAGENAME eq ember-launcher.exe" => "IMAGENAME eq ember-launcher.exe",
}

/// Product home used by the Windows installer's About link.
pub const ABOUT_URL: &str = if cfg!(horizon_fork_launcher) {
    horizon_addresses::FORK_LAUNCHER_ABOUT
} else {
    horizon_addresses::LAUNCHER_ABOUT
};

/// The complete launcher-owned suffix, not just a generic leaf selected by an override.
/// Uninstallation keeps the existing named-folder guard for relocated data as well.
pub fn owns_launcher_data_dir(path: &std::path::Path) -> bool {
    let mut actual = path.components().rev();
    std::path::Path::new(LAUNCHER_FOLDER)
        .components()
        .rev()
        .all(|expected| {
            actual.next().is_some_and(|component| {
                component
                    .as_os_str()
                    .eq_ignore_ascii_case(expected.as_os_str())
            })
        })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    #[test]
    fn data_removal_requires_the_complete_owned_namespace() {
        let profile = Path::new("profile");
        assert!(owns_launcher_data_dir(&profile.join(LAUNCHER_FOLDER)));
        assert!(owns_launcher_data_dir(
            &profile.join(LAUNCHER_FOLDER.to_ascii_uppercase())
        ));
        let other = "horizon-launcher";
        for unowned in [
            other,
            "launcher",
            "unrelated/launcher",
            "not-horizon-launcher",
        ] {
            assert!(!owns_launcher_data_dir(&profile.join(unowned)), "{unowned}");
        }
    }
}
