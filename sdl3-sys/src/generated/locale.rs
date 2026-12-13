//! SDL locale services.
//!
//! This provides a way to get a list of preferred locales (language plus
//! country) for the user. There is exactly one function:
//! [`SDL_GetPreferredLocales()`], which handles all the heavy lifting, and offers
//! documentation on all the strange ways humans might have configured their
//! language settings.

use super::stdinc::*;

use super::error::*;

/// A struct to provide locale data.
///
/// Locale data is split into a spoken language, like English, and an optional
/// country, like Canada.
///
/// Language strings are ISO-639 language specifiers (such as "en" for English,
/// "de" for German, etc). Country strings are ISO-3166 country codes (such as
/// "US" for the United States, "CA" for Canada, etc). The country might be
/// NULL if there's no specific guidance on them (so you might have `{ "en",
/// "US" }` for American English, but `{ "en", NULL }` means "English language,
/// generically"). Language strings are never NULL.
///
/// Please note that not all of these strings are 2 characters; some are three
/// or more.
///
/// ## Availability
/// This struct is available since SDL 3.2.0.
///
/// ## See also
/// - [`SDL_GetPreferredLocales`]
#[repr(C)]
#[derive(Clone, Copy)]
#[cfg_attr(feature = "debug-impls", derive(Debug))]
pub struct SDL_Locale {
    /// A language name, like "en" for English.
    pub language: *const ::core::ffi::c_char,
    /// A country, like "US" for America. Can be NULL.
    pub country: *const ::core::ffi::c_char,
}

impl ::core::default::Default for SDL_Locale {
    /// Initialize all fields to zero
    #[inline(always)]
    fn default() -> Self {
        unsafe { ::core::mem::MaybeUninit::<Self>::zeroed().assume_init() }
    }
}

unsafe extern "C" {
    /// Report the user's preferred locale.
    ///
    /// This returns a NULL-terminated array of pointers to locale information. The
    /// returned list of locales are in the order of the user's preference. For
    /// example, a German citizen that is fluent in US English and knows enough
    /// Japanese to navigate around Tokyo might have a list like:
    ///
    /// ```c
    /// {
    ///     { "de", "DE" },
    ///     { "en", "US" },
    ///     { "jp", NULL },
    ///     NULL
    /// }
    /// ```
    ///
    /// Someone from England might prefer British English (where "color" is spelled
    /// "colour", etc), but will settle for anything like it:
    ///
    /// ```c
    /// {
    ///     { "en", "GB" },
    ///     { "en", NULL },
    ///     NULL
    /// }
    /// ```
    ///
    /// This function returns NULL on error, including when the platform does not
    /// supply this information at all.
    ///
    /// Note that this information is merely guidance; some platforms don't supply
    /// it, some only supply a single language ever, some don't ever provide
    /// country information, etc. Be prepared to receive surprising results and
    /// plan to have fallbacks.
    ///
    /// This might be a "slow" call that has to query the operating system. It's
    /// best to ask for this once and save the results. However, this list can
    /// change, usually because the user has changed a system preference outside of
    /// your program; SDL will send an [`SDL_EVENT_LOCALE_CHANGED`] event in this case,
    /// if possible, and you can call this function again to get an updated copy of
    /// preferred locales.
    ///
    /// The returned pointer is a single allocation (all the strings and structures
    /// are allocated in a single chunk, even though they look like separate data),
    /// and should be disposed of with a single call to [`SDL_free()`] when it is no
    /// longer needed.
    ///
    /// If not NULL, `*count` will be set to number of items returned, not counting
    /// the terminating NULL pointer. `count` may be NULL if one plans to simply
    /// iterate the returned array directly.
    ///
    /// ## Parameters
    /// - `count`: a pointer filled in with the number of locales returned, may
    ///   be NULL.
    ///
    /// ## Return value
    /// Returns a NULL-terminated array of locale pointers, or NULL on failure;
    ///   call [`SDL_GetError()`] for more information. Call [`SDL_free()`] when
    ///   done with this pointer.
    ///
    /// ## Thread safety
    /// This function is not thread safe.
    ///
    /// ## Availability
    /// This function is available since SDL 3.2.0.
    pub fn SDL_GetPreferredLocales(count: *mut ::core::ffi::c_int) -> *mut *mut SDL_Locale;
}

#[cfg(doc)]
use crate::everything::*;
