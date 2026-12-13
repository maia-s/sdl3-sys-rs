//! Metadata for items in the `crate::notification` module

use super::*;

pub const METADATA_SDL_PROP_GLOBAL_NOTIFICATION_HEADER_ICON_STRING: Property = Property {
    module: "notification",
    name: "SDL_PROP_GLOBAL_NOTIFICATION_HEADER_ICON_STRING",
    short_name: "GLOBAL_NOTIFICATION_HEADER_ICON_STRING",
    value: crate::notification::SDL_PROP_GLOBAL_NOTIFICATION_HEADER_ICON_STRING,
    ty: PropertyType::STRING,
    doc: Some(
        "The path to an image to be used as the header icon for system notifications\non some platforms.\n\nThis is required on: - Windows - *nix when not running in a container, and\nno .desktop entry is available\n\nImage types supported depend on the platform, but .png generally offers the\nbest compatability.\n\nOn *nix platforms, this can also be the name of a system icon, as specified\nby the Icon Naming Specification.\n\nCan be set before calling [`SDL_ShowNotificationWithProperties()`] or\n[`SDL_ShowNotification()`] for the first time.\n\n## Availability\nThis macro is available since SDL 3.6.0.\n",
    ),
    available_since: Some(SDL_VERSIONNUM(3, 6, 0)),
};
pub const METADATA_SDL_PROP_NOTIFICATION_ACTIONS_POINTER: Property = Property {
    module: "notification",
    name: "SDL_PROP_NOTIFICATION_ACTIONS_POINTER",
    short_name: "NOTIFICATION_ACTIONS_POINTER",
    value: crate::notification::SDL_PROP_NOTIFICATION_ACTIONS_POINTER,
    ty: PropertyType::POINTER,
    doc: None,
    available_since: None,
};
pub const METADATA_SDL_PROP_NOTIFICATION_ACTION_COUNT_NUMBER: Property = Property {
    module: "notification",
    name: "SDL_PROP_NOTIFICATION_ACTION_COUNT_NUMBER",
    short_name: "NOTIFICATION_ACTION_COUNT_NUMBER",
    value: crate::notification::SDL_PROP_NOTIFICATION_ACTION_COUNT_NUMBER,
    ty: PropertyType::NUMBER,
    doc: None,
    available_since: None,
};
pub const METADATA_SDL_PROP_NOTIFICATION_IMAGE_POINTER: Property = Property {
    module: "notification",
    name: "SDL_PROP_NOTIFICATION_IMAGE_POINTER",
    short_name: "NOTIFICATION_IMAGE_POINTER",
    value: crate::notification::SDL_PROP_NOTIFICATION_IMAGE_POINTER,
    ty: PropertyType::POINTER,
    doc: None,
    available_since: None,
};
pub const METADATA_SDL_PROP_NOTIFICATION_MESSAGE_STRING: Property = Property {
    module: "notification",
    name: "SDL_PROP_NOTIFICATION_MESSAGE_STRING",
    short_name: "NOTIFICATION_MESSAGE_STRING",
    value: crate::notification::SDL_PROP_NOTIFICATION_MESSAGE_STRING,
    ty: PropertyType::STRING,
    doc: None,
    available_since: None,
};
pub const METADATA_SDL_PROP_NOTIFICATION_PRIORITY_NUMBER: Property = Property {
    module: "notification",
    name: "SDL_PROP_NOTIFICATION_PRIORITY_NUMBER",
    short_name: "NOTIFICATION_PRIORITY_NUMBER",
    value: crate::notification::SDL_PROP_NOTIFICATION_PRIORITY_NUMBER,
    ty: PropertyType::NUMBER,
    doc: None,
    available_since: None,
};
pub const METADATA_SDL_PROP_NOTIFICATION_REPLACES_NUMBER: Property = Property {
    module: "notification",
    name: "SDL_PROP_NOTIFICATION_REPLACES_NUMBER",
    short_name: "NOTIFICATION_REPLACES_NUMBER",
    value: crate::notification::SDL_PROP_NOTIFICATION_REPLACES_NUMBER,
    ty: PropertyType::NUMBER,
    doc: None,
    available_since: None,
};
pub const METADATA_SDL_PROP_NOTIFICATION_SOUND_STRING: Property = Property {
    module: "notification",
    name: "SDL_PROP_NOTIFICATION_SOUND_STRING",
    short_name: "NOTIFICATION_SOUND_STRING",
    value: crate::notification::SDL_PROP_NOTIFICATION_SOUND_STRING,
    ty: PropertyType::STRING,
    doc: None,
    available_since: None,
};
pub const METADATA_SDL_PROP_NOTIFICATION_TRANSIENT_BOOLEAN: Property = Property {
    module: "notification",
    name: "SDL_PROP_NOTIFICATION_TRANSIENT_BOOLEAN",
    short_name: "NOTIFICATION_TRANSIENT_BOOLEAN",
    value: crate::notification::SDL_PROP_NOTIFICATION_TRANSIENT_BOOLEAN,
    ty: PropertyType::BOOLEAN,
    doc: None,
    available_since: None,
};
pub const METADATA_SDL_PROP_NOTIFICATION_TITLE_STRING: Property = Property {
    module: "notification",
    name: "SDL_PROP_NOTIFICATION_TITLE_STRING",
    short_name: "NOTIFICATION_TITLE_STRING",
    value: crate::notification::SDL_PROP_NOTIFICATION_TITLE_STRING,
    ty: PropertyType::STRING,
    doc: None,
    available_since: None,
};
pub const METADATA_SDL_NotificationID: Group = Group {
    module: "notification",
    kind: GroupKind::Id,
    name: "SDL_NotificationID",
    short_name: "NotificationID",
    doc: Some(
        "The identifier for a system notification.\n\n## Availability\nThis datatype is available since SDL 3.6.0.\n",
    ),
    available_since: Some(SDL_VERSIONNUM(3, 6, 0)),
    values: &[],
};
pub const METADATA_SDL_NotificationPriority: Group = Group {
    module: "notification",
    kind: GroupKind::Enum,
    name: "SDL_NotificationPriority",
    short_name: "NotificationPriority",
    doc: Some(
        "The priority of a system notification.\n\n## Availability\nThis enum is available since SDL 3.6.0.\n",
    ),
    available_since: Some(SDL_VERSIONNUM(3, 6, 0)),
    values: &[
        GroupValue {
            name: "SDL_NOTIFICATION_PRIORITY_LOW",
            short_name: "LOW",
            doc: Some("Lowest priority.\n"),
            available_since: None,
        },
        GroupValue {
            name: "SDL_NOTIFICATION_PRIORITY_NORMAL",
            short_name: "NORMAL",
            doc: Some("Normal/medium priority.\n"),
            available_since: None,
        },
        GroupValue {
            name: "SDL_NOTIFICATION_PRIORITY_HIGH",
            short_name: "HIGH",
            doc: Some("High/important priority.\n"),
            available_since: None,
        },
        GroupValue {
            name: "SDL_NOTIFICATION_PRIORITY_CRITICAL",
            short_name: "CRITICAL",
            doc: Some(
                "Highest/critical priority. Note that this may override any \"Do Not Disturb\" settings and wake the screen.\n",
            ),
            available_since: None,
        },
    ],
};
pub const METADATA_SDL_NotificationActionType: Group = Group {
    module: "notification",
    kind: GroupKind::Enum,
    name: "SDL_NotificationActionType",
    short_name: "NotificationActionType",
    doc: Some(
        "The type of a system notification action.\n\n## Availability\nThis enum is available since SDL 3.6.0.\n",
    ),
    available_since: Some(SDL_VERSIONNUM(3, 6, 0)),
    values: &[GroupValue {
        name: "SDL_NOTIFICATION_ACTION_TYPE_BUTTON",
        short_name: "SDL_NOTIFICATION_ACTION_TYPE_BUTTON",
        doc: Some("Adds a button to the notification that generates feedback when activated.\n"),
        available_since: None,
    }],
};
pub const METADATA_SDL_NotificationAction__AnonStruct1: Struct = Struct {
    module: "notification",
    kind: StructKind::Struct,
    name: "SDL_NotificationAction__AnonStruct1",
    doc: None,
    available_since: None,
    fields: &[
        Field {
            name: "r#type",
            doc: Some("[`SDL_NOTIFICATION_ACTION_TYPE_BUTTON`]\n"),
            available_since: None,
            ty: "SDL_NotificationActionType",
        },
        Field {
            name: "action_id",
            doc: Some(
                "The identifier string for the button. 'default' is a reserved identifier and must not be used.\n",
            ),
            available_since: None,
            ty: "*const ::core::ffi::c_char",
        },
        Field {
            name: "action_label",
            doc: Some(
                "The localized label for the button associated with the action, in UTF-8 encoding.\n",
            ),
            available_since: None,
            ty: "*const ::core::ffi::c_char",
        },
    ],
};
pub const METADATA_SDL_NotificationAction: Struct = Struct {
    module: "notification",
    kind: StructKind::Union,
    name: "SDL_NotificationAction",
    doc: Some(
        "Notification structure describing actions that can be used to allow users\nto interact with notification dialogs.\n\nExactly How they are presented depends on the platform and implementation.\n\nUser interactions with a notification are reported via events with the type\n[`SDL_EVENT_NOTIFICATION_ACTION_INVOKED`].\n\nAction types: - button: A button with a localized text label, which\ngenerates feedback when activated.\n\n## Availability\nThis struct is available since SDL 3.6.0.\n\n## See also\n- [`SDL_NotificationEvent`]\n- [`SDL_NotificationActionType`]\n\n## Notes for `sdl3-sys`\nThis struct has padding fields which shouldn't be accessed directly; use struct update syntax with e.g. `..Default::default()` for manual construction.\n",
    ),
    available_since: Some(SDL_VERSIONNUM(3, 6, 0)),
    fields: &[
        Field {
            name: "r#type",
            doc: None,
            available_since: None,
            ty: "SDL_NotificationActionType",
        },
        Field {
            name: "button",
            doc: None,
            available_since: None,
            ty: "SDL_NotificationAction__AnonStruct1",
        },
        Field {
            name: "padding",
            doc: None,
            available_since: None,
            ty: "[Uint8; 128]",
        },
    ],
};
