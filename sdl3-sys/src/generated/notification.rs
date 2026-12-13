//! Notifications are temporary popup dialogs that passively present
//! information to the user, or prompt user action. They are managed and
//! presented by the system, and can present simple options for user feedback,
//! usually in the form of buttons.
//!
//! The capabilities of notifications, and how they are displayed, vary between
//! systems, but they generally allow for a title, message body, an associated
//! image, and buttons to allow the user to provide feedback.
//!
//! How notifications are presented and handled are subject to system policy,
//! and it should not be assumed that showing a notification means that the
//! user will see it immediately, if at all. The user may disable notifications
//! for certain applications, they may be suppressed based on the current
//! activity, and most systems provide a "do not disturb" mode that universally
//! silences notifications when activated.
//!
//! There is both a customizable function
//! `SDL_ShowNotificationWithProperties()` that offers many options for what is
//! displayed, and also a much-simplified version `SDL_ShowNotification()`,
//! which simply takes a header (required), message (optional), image
//! (optional), and button array (optional).

use super::properties::*;

use super::stdinc::*;

use super::surface::*;

/// The path to an image to be used as the header icon for system notifications
/// on some platforms.
///
/// This is required on: - Windows - *nix when not running in a container, and
/// no .desktop entry is available
///
/// Image types supported depend on the platform, but .png generally offers the
/// best compatability.
///
/// On *nix platforms, this can also be the name of a system icon, as specified
/// by the Icon Naming Specification.
///
/// Can be set before calling [`SDL_ShowNotificationWithProperties()`] or
/// [`SDL_ShowNotification()`] for the first time.
///
/// ## Availability
/// This macro is available since SDL 3.6.0.
pub const SDL_PROP_GLOBAL_NOTIFICATION_HEADER_ICON_STRING: *const ::core::ffi::c_char =
    c"SDL.notification.header_icon".as_ptr();

/// The identifier for a system notification.
///
/// ## Availability
/// This datatype is available since SDL 3.6.0.
#[repr(transparent)]
#[derive(Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "debug-impls", derive(Debug))]
pub struct SDL_NotificationID(pub Uint32);

impl ::core::cmp::PartialEq<Uint32> for SDL_NotificationID {
    #[inline(always)]
    fn eq(&self, other: &Uint32) -> bool {
        &self.0 == other
    }
}

impl ::core::cmp::PartialEq<SDL_NotificationID> for Uint32 {
    #[inline(always)]
    fn eq(&self, other: &SDL_NotificationID) -> bool {
        self == &other.0
    }
}

impl From<SDL_NotificationID> for Uint32 {
    #[inline(always)]
    fn from(value: SDL_NotificationID) -> Self {
        value.0
    }
}

#[cfg(feature = "display-impls")]
impl ::core::fmt::Display for SDL_NotificationID {
    #[inline(always)]
    fn fmt(&self, f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
        <Uint32 as ::core::fmt::Display>::fmt(&self.0, f)
    }
}

impl SDL_NotificationID {
    /// Initialize a `SDL_NotificationID` from a raw value.
    #[inline(always)]
    pub const fn new(value: Uint32) -> Self {
        Self(value)
    }
}

impl SDL_NotificationID {
    /// Get a copy of the inner raw value.
    #[inline(always)]
    pub const fn value(&self) -> Uint32 {
        self.0
    }
}

#[cfg(feature = "metadata")]
impl sdl3_sys::metadata::GroupMetadata for SDL_NotificationID {
    const GROUP_METADATA: &'static sdl3_sys::metadata::Group =
        &crate::metadata::notification::METADATA_SDL_NotificationID;
}

/// The priority of a system notification.
///
/// ## Availability
/// This enum is available since SDL 3.6.0.
///
/// ## Known values (`sdl3-sys`)
/// | Associated constant | Global constant | Description |
/// | ------------------- | --------------- | ----------- |
/// | [`LOW`](SDL_NotificationPriority::LOW) | [`SDL_NOTIFICATION_PRIORITY_LOW`] | Lowest priority. |
/// | [`NORMAL`](SDL_NotificationPriority::NORMAL) | [`SDL_NOTIFICATION_PRIORITY_NORMAL`] | Normal/medium priority. |
/// | [`HIGH`](SDL_NotificationPriority::HIGH) | [`SDL_NOTIFICATION_PRIORITY_HIGH`] | High/important priority. |
/// | [`CRITICAL`](SDL_NotificationPriority::CRITICAL) | [`SDL_NOTIFICATION_PRIORITY_CRITICAL`] | Highest/critical priority. Note that this may override any "Do Not Disturb" settings and wake the screen. |
#[repr(transparent)]
#[derive(Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct SDL_NotificationPriority(pub ::core::ffi::c_int);

impl ::core::cmp::PartialEq<::core::ffi::c_int> for SDL_NotificationPriority {
    #[inline(always)]
    fn eq(&self, other: &::core::ffi::c_int) -> bool {
        &self.0 == other
    }
}

impl ::core::cmp::PartialEq<SDL_NotificationPriority> for ::core::ffi::c_int {
    #[inline(always)]
    fn eq(&self, other: &SDL_NotificationPriority) -> bool {
        self == &other.0
    }
}

impl From<SDL_NotificationPriority> for ::core::ffi::c_int {
    #[inline(always)]
    fn from(value: SDL_NotificationPriority) -> Self {
        value.0
    }
}

#[cfg(feature = "debug-impls")]
impl ::core::fmt::Debug for SDL_NotificationPriority {
    fn fmt(&self, f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
        #[allow(unreachable_patterns)]
        f.write_str(match *self {
            Self::LOW => "SDL_NOTIFICATION_PRIORITY_LOW",
            Self::NORMAL => "SDL_NOTIFICATION_PRIORITY_NORMAL",
            Self::HIGH => "SDL_NOTIFICATION_PRIORITY_HIGH",
            Self::CRITICAL => "SDL_NOTIFICATION_PRIORITY_CRITICAL",

            _ => return write!(f, "SDL_NotificationPriority({})", self.0),
        })
    }
}

impl SDL_NotificationPriority {
    /// Lowest priority.
    pub const LOW: Self = Self((-1_i32 as ::core::ffi::c_int));
    /// Normal/medium priority.
    pub const NORMAL: Self = Self((0 as ::core::ffi::c_int));
    /// High/important priority.
    pub const HIGH: Self = Self((1 as ::core::ffi::c_int));
    /// Highest/critical priority. Note that this may override any "Do Not Disturb" settings and wake the screen.
    pub const CRITICAL: Self = Self((2 as ::core::ffi::c_int));
}

/// Lowest priority.
pub const SDL_NOTIFICATION_PRIORITY_LOW: SDL_NotificationPriority = SDL_NotificationPriority::LOW;
/// Normal/medium priority.
pub const SDL_NOTIFICATION_PRIORITY_NORMAL: SDL_NotificationPriority =
    SDL_NotificationPriority::NORMAL;
/// High/important priority.
pub const SDL_NOTIFICATION_PRIORITY_HIGH: SDL_NotificationPriority = SDL_NotificationPriority::HIGH;
/// Highest/critical priority. Note that this may override any "Do Not Disturb" settings and wake the screen.
pub const SDL_NOTIFICATION_PRIORITY_CRITICAL: SDL_NotificationPriority =
    SDL_NotificationPriority::CRITICAL;

impl SDL_NotificationPriority {
    /// Initialize a `SDL_NotificationPriority` from a raw value.
    #[inline(always)]
    pub const fn new(value: ::core::ffi::c_int) -> Self {
        Self(value)
    }
}

impl SDL_NotificationPriority {
    /// Get a copy of the inner raw value.
    #[inline(always)]
    pub const fn value(&self) -> ::core::ffi::c_int {
        self.0
    }
}

#[cfg(feature = "metadata")]
impl sdl3_sys::metadata::GroupMetadata for SDL_NotificationPriority {
    const GROUP_METADATA: &'static sdl3_sys::metadata::Group =
        &crate::metadata::notification::METADATA_SDL_NotificationPriority;
}

/// The type of a system notification action.
///
/// ## Availability
/// This enum is available since SDL 3.6.0.
///
/// ## Known values (`sdl3-sys`)
/// | Associated constant | Global constant | Description |
/// | ------------------- | --------------- | ----------- |
/// | [`SDL_NOTIFICATION_ACTION_TYPE_BUTTON`](SDL_NotificationActionType::SDL_NOTIFICATION_ACTION_TYPE_BUTTON) | [`SDL_NOTIFICATION_ACTION_TYPE_BUTTON`] | Adds a button to the notification that generates feedback when activated. |
#[repr(transparent)]
#[derive(Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct SDL_NotificationActionType(pub ::core::ffi::c_int);

impl ::core::cmp::PartialEq<::core::ffi::c_int> for SDL_NotificationActionType {
    #[inline(always)]
    fn eq(&self, other: &::core::ffi::c_int) -> bool {
        &self.0 == other
    }
}

impl ::core::cmp::PartialEq<SDL_NotificationActionType> for ::core::ffi::c_int {
    #[inline(always)]
    fn eq(&self, other: &SDL_NotificationActionType) -> bool {
        self == &other.0
    }
}

impl From<SDL_NotificationActionType> for ::core::ffi::c_int {
    #[inline(always)]
    fn from(value: SDL_NotificationActionType) -> Self {
        value.0
    }
}

#[cfg(feature = "debug-impls")]
impl ::core::fmt::Debug for SDL_NotificationActionType {
    fn fmt(&self, f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
        #[allow(unreachable_patterns)]
        f.write_str(match *self {
            Self::SDL_NOTIFICATION_ACTION_TYPE_BUTTON => "SDL_NOTIFICATION_ACTION_TYPE_BUTTON",

            _ => return write!(f, "SDL_NotificationActionType({})", self.0),
        })
    }
}

impl SDL_NotificationActionType {
    /// Adds a button to the notification that generates feedback when activated.
    pub const SDL_NOTIFICATION_ACTION_TYPE_BUTTON: Self = Self((1 as ::core::ffi::c_int));
}

/// Adds a button to the notification that generates feedback when activated.
pub const SDL_NOTIFICATION_ACTION_TYPE_BUTTON: SDL_NotificationActionType =
    SDL_NotificationActionType::SDL_NOTIFICATION_ACTION_TYPE_BUTTON;

impl SDL_NotificationActionType {
    /// Initialize a `SDL_NotificationActionType` from a raw value.
    #[inline(always)]
    pub const fn new(value: ::core::ffi::c_int) -> Self {
        Self(value)
    }
}

impl SDL_NotificationActionType {
    /// Get a copy of the inner raw value.
    #[inline(always)]
    pub const fn value(&self) -> ::core::ffi::c_int {
        self.0
    }
}

#[cfg(feature = "metadata")]
impl sdl3_sys::metadata::GroupMetadata for SDL_NotificationActionType {
    const GROUP_METADATA: &'static sdl3_sys::metadata::Group =
        &crate::metadata::notification::METADATA_SDL_NotificationActionType;
}

/// Notification structure describing actions that can be used to allow users
/// to interact with notification dialogs.
///
/// Exactly How they are presented depends on the platform and implementation.
///
/// User interactions with a notification are reported via events with the type
/// [`SDL_EVENT_NOTIFICATION_ACTION_INVOKED`].
///
/// Action types: - button: A button with a localized text label, which
/// generates feedback when activated.
///
/// ## Availability
/// This struct is available since SDL 3.6.0.
///
/// ## See also
/// - [`SDL_NotificationEvent`]
/// - [`SDL_NotificationActionType`]
///
/// ## Notes for `sdl3-sys`
/// This struct has padding fields which shouldn't be accessed directly; use struct update syntax with e.g. `..Default::default()` for manual construction.
#[repr(C)]
#[derive(Clone, Copy)]
pub union SDL_NotificationAction {
    pub r#type: SDL_NotificationActionType,
    pub button: SDL_NotificationAction__AnonStruct1,
    #[deprecated(note = "padding fields are exempt from semver; init with `..Default::default()`")]
    pub padding: [Uint8; 128],
}

impl ::core::default::Default for SDL_NotificationAction {
    /// Initialize all fields to zero
    #[inline(always)]
    fn default() -> Self {
        unsafe { ::core::mem::MaybeUninit::<Self>::zeroed().assume_init() }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
#[cfg_attr(feature = "debug-impls", derive(Debug))]
pub struct SDL_NotificationAction__AnonStruct1 {
    /// [`SDL_NOTIFICATION_ACTION_TYPE_BUTTON`]
    pub r#type: SDL_NotificationActionType,
    /// The identifier string for the button. 'default' is a reserved identifier and must not be used.
    pub action_id: *const ::core::ffi::c_char,
    /// The localized label for the button associated with the action, in UTF-8 encoding.
    pub action_label: *const ::core::ffi::c_char,
}

impl ::core::default::Default for SDL_NotificationAction__AnonStruct1 {
    /// Initialize all fields to zero
    #[inline(always)]
    fn default() -> Self {
        unsafe { ::core::mem::MaybeUninit::<Self>::zeroed().assume_init() }
    }
}

pub const SDL_PROP_NOTIFICATION_ACTIONS_POINTER: *const ::core::ffi::c_char =
    c"SDL.notification.actions".as_ptr();

pub const SDL_PROP_NOTIFICATION_ACTION_COUNT_NUMBER: *const ::core::ffi::c_char =
    c"SDL.notification.action_count".as_ptr();

pub const SDL_PROP_NOTIFICATION_IMAGE_POINTER: *const ::core::ffi::c_char =
    c"SDL.notification.image".as_ptr();

pub const SDL_PROP_NOTIFICATION_MESSAGE_STRING: *const ::core::ffi::c_char =
    c"SDL.notification.message".as_ptr();

pub const SDL_PROP_NOTIFICATION_PRIORITY_NUMBER: *const ::core::ffi::c_char =
    c"SDL.notification.priority".as_ptr();

pub const SDL_PROP_NOTIFICATION_REPLACES_NUMBER: *const ::core::ffi::c_char =
    c"SDL.notification.replaces".as_ptr();

pub const SDL_PROP_NOTIFICATION_SOUND_STRING: *const ::core::ffi::c_char =
    c"SDL.notification.sound".as_ptr();

pub const SDL_PROP_NOTIFICATION_TRANSIENT_BOOLEAN: *const ::core::ffi::c_char =
    c"SDL.notification.transient".as_ptr();

pub const SDL_PROP_NOTIFICATION_TITLE_STRING: *const ::core::ffi::c_char =
    c"SDL.notification.title".as_ptr();

unsafe extern "C" {
    /// Requests permission from the system to display notifications.
    ///
    /// A return value of `true` only means that the system supports notifications,
    /// and that the request for permission was successfully issued. It does not
    /// reflect any user settings to allow or deny notifications.
    ///
    /// ## Return value
    /// Returns True on success or false on failure; call [`SDL_GetError()`] for more
    ///   information.
    ///
    /// ## Availability
    /// This function is available since SDL 3.6.0.
    ///
    /// ## See also
    /// - [`SDL_ShowNotification`]
    /// - [`SDL_ShowNotificationWithProperties`]
    /// - [`SDL_NotificationAction`]
    pub fn SDL_RequestNotificationPermission() -> ::core::primitive::bool;
}

unsafe extern "C" {
    /// Show a system notification.
    ///
    /// System notifications are small, asynchronous popup windows that notify the
    /// user of some information. How they are displayed is system dependent.
    ///
    /// These are the supported properties:
    ///
    /// - [`SDL_PROP_NOTIFICATION_TITLE_STRING`]\: the title of the notification, in
    ///   UTF-8 encoding. This property is required.
    /// - [`SDL_PROP_NOTIFICATION_ACTIONS_POINTER`]\: An array of pointers to
    ///   [`SDL_NotificationAction`] structs that will add actions to the
    ///   notification, usually in the form of buttons or menu items. Note that
    ///   systems may have a limit on the maximum number of actions that a
    ///   notification can have.
    /// - [`SDL_PROP_NOTIFICATIONS_ACTION_COUNT_NUMBER`]\: the number of actions in
    ///   the array of actions, if it exists.
    /// - [`SDL_PROP_NOTIFICATION_IMAGE_POINTER`]\: a pointer to an [`SDL_Surface`]
    ///   containing an image that will be attached to the notification. In most
    ///   cases, the image is displayed in the form of a large icon or thumbnail
    ///   alongside the message body. Notifications on Apple platforms can be
    ///   expanded to show a larger format image.
    /// - [`SDL_PROP_NOTIFICATION_MESSAGE_STRING`]\: the message body of the
    ///   notification, in UTF-8 encoding.
    /// - [`SDL_PROP_NOTIFICATION_PRIORITY_NUMBER`]\: an [`SDL_NotificationPriority`]
    ///   value representing the notification priority.
    /// - [`SDL_PROP_NOTIFICATION_REPLACES_NUMBER`]\: the [`SDL_NotificationID`] of a
    ///   previously shown notification that this notification should replace.
    /// - [`SDL_PROP_NOTIFICATION_SOUND_STRING`]\: sets a sound to play when the
    ///   notification is shown. This can have the value "default", to play the
    ///   system default notification sound, "silent", to play no sound, or contain
    ///   the path to a file with a custom sound. The paths and formats that can be
    ///   used for custom sounds are system-specific, and can have some
    ///   restrictions, depending on the platform:
    /// - Apple platforms require that the sound file is contained within the app
    ///   bundle. Supported formats are: Linear PCM, MA4 (IMA/ADPCM), uLaw, or
    ///   aLaw, in an .aiff, .wav, or .caf file.
    /// - Windows can only play custom notification sounds when the app is packaged
    ///   inside an MSIX installer. Playback from arbitrary file paths is not
    ///   supported. Supported formats are: .aac, .flac, .m4a, .mp3, .wav, and
    ///   .wma.
    /// - Unix platforms can generally load sounds from any arbitrary path, as long
    ///   as the read permissions are correct. Supported formats are: ogg/opus,
    ///   ogg/vorbis, and wav/pcm. If this property is not set, the system default
    ///   sound will be used.
    /// - [`SDL_PROP_NOTIFICATION_TRANSIENT_BOOLEAN`]\: true if the notification
    ///   should not persist in the system notification center after initially
    ///   being shown.
    ///
    /// Not all properties are supported by all platforms.
    ///
    /// Notifications are available on: - Windows 10 or higher - macOS 10.14 or
    /// higher - iOS 11 or higher - *nix platforms that support the
    /// org.freedesktop.Notifications, or org.freedesktop.portal.Notification
    /// interfaces
    ///
    /// ## Parameters
    /// - `props`: the properties to be used when creating this notification.
    ///
    /// ## Return value
    /// Returns A non-zero [`SDL_NotificationID`] on success or 0 on failure; call
    ///   [`SDL_GetError()`] for more information.
    ///
    /// ## Availability
    /// This function is available since SDL 3.6.0.
    ///
    /// ## See also
    /// - [`SDL_ShowNotification`]
    /// - [`SDL_NotificationAction`]
    /// - [`SDL_NotificationPriority`]
    /// - [`SDL_NotificationEvent`]
    pub fn SDL_ShowNotificationWithProperties(props: SDL_PropertiesID) -> SDL_NotificationID;
}

unsafe extern "C" {
    /// Show a system notification with normal priority.
    ///
    /// ## Parameters
    /// - `title`: UTF-8 title text, required.
    /// - `message`: UTF-8 message text, may be NULL.
    /// - `image`: The image associated with this notification, may be NULL.
    /// - `actions`: An array of actions to attach to the notification, may be
    ///   NULL.
    /// - `num_actions`: The number of actions in the actions array.
    ///
    /// ## Return value
    /// Returns A non-zero [`SDL_NotificationID`] on success or 0 on failure; call
    ///   [`SDL_GetError()`] for more information.
    ///
    /// ## Availability
    /// This function is available since SDL 3.6.0.
    ///
    /// ## See also
    /// - [`SDL_ShowNotificationWithProperties`]
    /// - [`SDL_NotificationAction`]
    /// - [`SDL_NotificationEvent`]
    pub fn SDL_ShowNotification(
        title: *const ::core::ffi::c_char,
        message: *const ::core::ffi::c_char,
        image: *mut SDL_Surface,
        actions: *mut SDL_NotificationAction,
        num_actions: ::core::ffi::c_int,
    ) -> SDL_NotificationID;
}

unsafe extern "C" {
    /// Remove a notification.
    ///
    /// ## Parameters
    /// - `notification`: the ID of the notification to remove.
    ///
    /// ## Return value
    /// Returns True on success or false on failure; call [`SDL_GetError()`] for more
    ///   information.
    ///
    /// ## Availability
    /// This function is available since SDL 3.6.0.
    ///
    /// ## See also
    /// - [`SDL_ShowNotificationWithProperties`]
    /// - [`SDL_ShowNotification`]
    pub fn SDL_RemoveNotification(notification: SDL_NotificationID) -> ::core::primitive::bool;
}

#[cfg(doc)]
use crate::everything::*;
