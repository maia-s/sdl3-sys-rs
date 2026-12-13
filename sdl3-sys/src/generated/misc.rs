//! SDL API functions that don't fit elsewhere.

use super::stdinc::*;

use super::error::*;

unsafe extern "C" {
    /// Open a URL/URI in the browser or other appropriate external application.
    ///
    /// Open a URL in a separate, system-provided application. How this works will
    /// vary wildly depending on the platform. This will likely launch what makes
    /// sense to handle a specific URL's protocol (a web browser for `http://`,
    /// etc), but it might also be able to launch file managers for directories and
    /// other things.
    ///
    /// What happens when you open a URL varies wildly as well: your game window
    /// may lose focus (and may or may not lose focus if your game was fullscreen
    /// or grabbing input at the time). On mobile devices, your app will likely
    /// move to the background or your process might be paused. Any given platform
    /// may or may not handle a given URL.
    ///
    /// If this is unimplemented (or simply unavailable) for a platform, this will
    /// fail with an error. A successful result does not mean the URL loaded, just
    /// that we launched _something_ to handle it (or at least believe we did).
    ///
    /// All this to say: this function can be useful, but you should definitely
    /// test it on every platform you target.
    ///
    /// ## Parameters
    /// - `url`: a valid URL/URI to open. Use `file:///full/path/to/file` for
    ///   local files, if supported.
    ///
    /// ## Return value
    /// Returns true on success or false on failure; call [`SDL_GetError()`] for more
    ///   information.
    ///
    /// ## Thread safety
    /// This function should only be called on the main thread.
    ///
    /// ## Availability
    /// This function is available since SDL 3.2.0.
    pub fn SDL_OpenURL(url: *const ::core::ffi::c_char) -> ::core::primitive::bool;
}

unsafe extern "C" {
    /// Encode a string for use in a URL.
    ///
    /// This encodes a string according to RFC3986 section 2, using
    /// "percent-encoding," which is the act of turning a single byte into a
    /// three-character sequence. For example, a space character (ASCII 32, or
    /// 0x20) is converted into the string "%20".
    ///
    /// Only certain bytes are encoded. What RFC3986 calls "unreserved characters"
    /// are not: low-ASCII alphanumeric chars, and four others: `=._~`.
    ///
    /// While using UTF-8 is encouraged, this function does not care if the string
    /// is well-formed UTF-8; it will treat the string as individual bytes to
    /// encode, with some of those bytes being unreserved characters.
    ///
    /// This function's primary use is encoding strings for use as parameters
    /// appended to a URL passed to [`SDL_OpenURL()`], however, this can _also_ be
    /// useful on some systems for passing a filesystem path with a "file://"
    /// prefix to that function to launch a file manager. In such cases, it would
    /// be better if '/' and '\\' aren't encoded, so one can pass a null-terminated
    /// list of characters to `no_encode_chars` to add to the list of characters
    /// that aren't encoded:
    ///
    /// ```c
    /// char *encoded = SDL_EncodeURL(MyFilePath, "/\\");
    /// ```
    ///
    /// These characters will be added to the normal "unreserved characters" list
    /// and not encoded. Passing NULL is valid and adds no characters to the list.
    ///
    /// ## Parameters
    /// - `str`: the string to encode.
    /// - `no_encode_chars`: a string of extra characters that are not to be
    ///   encoded.
    ///
    /// ## Return value
    /// Returns the encoded string or NULL on failure; call [`SDL_GetError()`] for
    ///   more information. This should be freed with [`SDL_free()`] when it is
    ///   no longer needed.
    ///
    /// ## Thread safety
    /// It is safe to call this function from any thread.
    ///
    /// ## Availability
    /// This function is available since SDL 3.6.0.
    pub fn SDL_EncodeURL(
        str: *const ::core::ffi::c_char,
        no_encode_chars: *const ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char;
}

#[cfg(doc)]
use crate::everything::*;
