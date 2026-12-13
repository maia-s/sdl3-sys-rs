//! Video support for WebGPU.

use super::video::*;

#[cfg_attr(all(feature = "nightly", doc), doc(cfg(all())))]
pub type WGPUSurface = *mut __WGPUSurface;

#[doc(hidden)]
#[repr(C)]
pub struct __WGPUSurface {
    _opaque: [::core::primitive::u8; 0],
}
#[cfg_attr(all(feature = "nightly", doc), doc(cfg(all())))]
pub type WGPUInstance = *mut __WGPUInstance;

#[doc(hidden)]
#[repr(C)]
pub struct __WGPUInstance {
    _opaque: [::core::primitive::u8; 0],
}
unsafe extern "C" {
    /// Create a new WebGPU surface.
    ///
    /// This will not configure the surface.
    ///
    /// ## Parameters
    /// - `window`: the window which the surface will attach itself to.
    /// - `instance`: a WebGPU instance.
    /// - `surface`: a pointer to a WGPUSurface handle to output the newly
    ///   created WebGPU surface.
    ///
    /// ## Return value
    /// Returns true on success or false on failure; call [`SDL_GetError()`] for more
    ///   information.
    ///
    /// ## Availability
    /// This function is available since SDL 3.6.0.
    ///
    /// ## See also
    /// - [`SDL_WGPU_DestroySurface`]
    pub fn SDL_WGPU_CreateSurface(
        window: *mut SDL_Window,
        instance: WGPUInstance,
        surface: *mut WGPUSurface,
    ) -> ::core::primitive::bool;
}

unsafe extern "C" {
    /// Destroy a WebGPU surface.
    ///
    /// ## Parameters
    /// - `surface`: the surface to destroy.
    ///
    /// ## Availability
    /// This function is available since SDL 3.6.0.
    ///
    /// ## See also
    /// - [`SDL_WGPU_CreateSurface`]
    pub fn SDL_WGPU_DestroySurface(surface: WGPUSurface);
}

#[cfg(doc)]
use crate::everything::*;
