//! Metadata for items in the `crate::system` module

use super::*;

pub const METADATA_SDL_FormFactor: Group = Group {
    module: "system",
    kind: GroupKind::Enum,
    name: "SDL_FormFactor",
    short_name: "FormFactor",
    doc: Some(
        "The possible form factors for a device.\n\n## Availability\nThis enum is available since SDL 3.6.0.\n\n## See also\n- [`SDL_GetDeviceFormFactor`]\n- [`SDL_GetDeviceFormFactorName`]\n",
    ),
    available_since: Some(SDL_VERSIONNUM(3, 6, 0)),
    values: &[
        GroupValue {
            name: "SDL_FORMFACTOR_UNKNOWN",
            short_name: "UNKNOWN",
            doc: None,
            available_since: None,
        },
        GroupValue {
            name: "SDL_FORMFACTOR_DESKTOP",
            short_name: "DESKTOP",
            doc: None,
            available_since: None,
        },
        GroupValue {
            name: "SDL_FORMFACTOR_LAPTOP",
            short_name: "LAPTOP",
            doc: None,
            available_since: None,
        },
        GroupValue {
            name: "SDL_FORMFACTOR_PHONE",
            short_name: "PHONE",
            doc: None,
            available_since: None,
        },
        GroupValue {
            name: "SDL_FORMFACTOR_TABLET",
            short_name: "TABLET",
            doc: None,
            available_since: None,
        },
        GroupValue {
            name: "SDL_FORMFACTOR_CONSOLE",
            short_name: "CONSOLE",
            doc: None,
            available_since: None,
        },
        GroupValue {
            name: "SDL_FORMFACTOR_HANDHELD",
            short_name: "HANDHELD",
            doc: None,
            available_since: None,
        },
        GroupValue {
            name: "SDL_FORMFACTOR_WATCH",
            short_name: "WATCH",
            doc: None,
            available_since: None,
        },
        GroupValue {
            name: "SDL_FORMFACTOR_TV",
            short_name: "TV",
            doc: None,
            available_since: None,
        },
        GroupValue {
            name: "SDL_FORMFACTOR_HEADSET",
            short_name: "HEADSET",
            doc: None,
            available_since: None,
        },
        GroupValue {
            name: "SDL_FORMFACTOR_CAR",
            short_name: "CAR",
            doc: None,
            available_since: None,
        },
    ],
};
pub const METADATA_SDL_Sandbox: Group = Group {
    module: "system",
    kind: GroupKind::Enum,
    name: "SDL_Sandbox",
    short_name: "Sandbox",
    doc: Some(
        "Application sandbox environment.\n\n## Availability\nThis enum is available since SDL 3.2.0.\n",
    ),
    available_since: Some(SDL_VERSIONNUM(3, 2, 0)),
    values: &[
        GroupValue {
            name: "SDL_SANDBOX_NONE",
            short_name: "NONE",
            doc: None,
            available_since: None,
        },
        GroupValue {
            name: "SDL_SANDBOX_UNKNOWN_CONTAINER",
            short_name: "UNKNOWN_CONTAINER",
            doc: None,
            available_since: None,
        },
        GroupValue {
            name: "SDL_SANDBOX_FLATPAK",
            short_name: "FLATPAK",
            doc: None,
            available_since: None,
        },
        GroupValue {
            name: "SDL_SANDBOX_SNAP",
            short_name: "SNAP",
            doc: None,
            available_since: None,
        },
        GroupValue {
            name: "SDL_SANDBOX_MACOS",
            short_name: "MACOS",
            doc: None,
            available_since: None,
        },
        GroupValue {
            name: "SDL_SANDBOX_LOMIRI",
            short_name: "LOMIRI",
            doc: Some("Available since SDL 3.6.0\n"),
            available_since: None,
        },
    ],
};
