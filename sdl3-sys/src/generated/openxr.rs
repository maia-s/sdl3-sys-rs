//! Functions for creating OpenXR handles for [GPU API](CategoryGPU) contexts.
//!
//! For the most part, OpenXR operates independent of SDL, but the graphics
//! initialization depends on direct support from the GPU API.

use super::stdinc::*;

use super::gpu::*;

apply_cfg!(#[cfg(not(doc))] => {
    pub const XR_NULL_HANDLE: ::core::primitive::u64 = (0 as ::core::primitive::u64);

    apply_cfg!(#[cfg(feature = "use-openxr-sys-v0-15")] => {
        #[cfg_attr(all(feature = "nightly", doc), doc(cfg(all())))]
        /// ## Notes for `sdl3-sys`
        /// Enable a `use-openxr-sys-*` feature to alias this to `StructureType` from the `openxr-sys` crate.
        ///
        /// ## Known values (`sdl3-sys`)
        /// | Associated constant | Global constant | Description |
        /// | ------------------- | --------------- | ----------- |
        /// | [`SESSION_CREATE_INFO`](XrStructureType::SESSION_CREATE_INFO) | [`XR_TYPE_SESSION_CREATE_INFO`] | |
        /// | [`SWAPCHAIN_CREATE_INFO`](XrStructureType::SWAPCHAIN_CREATE_INFO) | [`XR_TYPE_SWAPCHAIN_CREATE_INFO`] | |
        pub type XrStructureType = ::openxr_sys_v0_15::StructureType;
    });

    apply_cfg!(#[cfg(not(feature = "use-openxr-sys-v0-15"))] => {
        /// ## Notes for `sdl3-sys`
        /// Enable a `use-openxr-sys-*` feature to alias this to `StructureType` from the `openxr-sys` crate.
        ///
        /// ## Known values (`sdl3-sys`)
        /// | Associated constant | Global constant | Description |
        /// | ------------------- | --------------- | ----------- |
        /// | [`SESSION_CREATE_INFO`](XrStructureType::SESSION_CREATE_INFO) | [`XR_TYPE_SESSION_CREATE_INFO`] | |
        /// | [`SWAPCHAIN_CREATE_INFO`](XrStructureType::SWAPCHAIN_CREATE_INFO) | [`XR_TYPE_SWAPCHAIN_CREATE_INFO`] | |
        #[repr(transparent)]
        #[derive(Clone, Copy)]
        #[derive(Default)]
        #[derive(PartialEq, Eq, PartialOrd, Ord, Hash)]
        pub struct XrStructureType(pub ::core::ffi::c_int);

        impl ::core::cmp::PartialEq<::core::ffi::c_int> for XrStructureType {
            #[inline(always)]
            fn eq(&self, other: &::core::ffi::c_int) -> bool {
                &self.0 == other
            }
        }

        impl ::core::cmp::PartialEq<XrStructureType> for ::core::ffi::c_int {
            #[inline(always)]
            fn eq(&self, other: &XrStructureType) -> bool {
                self == &other.0
            }
        }

        impl From<XrStructureType> for ::core::ffi::c_int {
            #[inline(always)]
            fn from(value: XrStructureType) -> Self {
                value.0
            }
        }

        #[cfg(feature = "debug-impls")]
        impl ::core::fmt::Debug for XrStructureType {
            fn fmt(&self, f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
                #[allow(unreachable_patterns)]
                f.write_str(match *self {
                    Self::SESSION_CREATE_INFO => "XR_TYPE_SESSION_CREATE_INFO",
        Self::SWAPCHAIN_CREATE_INFO => "XR_TYPE_SWAPCHAIN_CREATE_INFO",

                    _ => return write!(f, "XrStructureType({})", self.0),
                })
            }
        }

        impl XrStructureType {
            pub const SESSION_CREATE_INFO: Self = Self((8 as ::core::ffi::c_int));
            pub const SWAPCHAIN_CREATE_INFO: Self = Self((9 as ::core::ffi::c_int));
        }

        pub const XR_TYPE_SESSION_CREATE_INFO: XrStructureType = XrStructureType::SESSION_CREATE_INFO;
        pub const XR_TYPE_SWAPCHAIN_CREATE_INFO: XrStructureType = XrStructureType::SWAPCHAIN_CREATE_INFO;

        impl XrStructureType {
            /// Initialize a `XrStructureType` from a raw value.
            #[inline(always)]
            pub const fn new(value: ::core::ffi::c_int) -> Self {
                Self(value)
            }
        }

        impl XrStructureType {
            /// Get a copy of the inner raw value.
            #[inline(always)]
            pub const fn value(&self) -> ::core::ffi::c_int {
                self.0
            }
        }

        #[cfg(feature = "metadata")]
        impl sdl3_sys::metadata::GroupMetadata for XrStructureType {
            const GROUP_METADATA: &'static sdl3_sys::metadata::Group = &crate::metadata::openxr::METADATA_XrStructureType;
        }


    });

    apply_cfg!(#[cfg(feature = "use-openxr-sys-v0-15")] => {
        #[cfg_attr(all(feature = "nightly", doc), doc(cfg(all())))]
        /// (`sdl3-sys`) Enable a `use-openxr-sys-*` feature to alias this to `Instance` from the `openxr-sys` crate. Otherwise it's an opaque handle.
        pub type XrInstance = ::openxr_sys_v0_15::Instance;
    });

    apply_cfg!(#[cfg(not(feature = "use-openxr-sys-v0-15"))] => {
        #[cfg_attr(all(feature = "nightly", doc), doc(cfg(all())))]
        /// (`sdl3-sys`) Enable a `use-openxr-sys-*` feature to alias this to `Instance` from the `openxr-sys` crate. Otherwise it's an opaque handle.
        #[repr(transparent)]
        pub struct XrInstance { _opaque: u64 }
    });

    apply_cfg!(#[cfg(feature = "use-openxr-sys-v0-15")] => {
        #[cfg_attr(all(feature = "nightly", doc), doc(cfg(all())))]
        /// (`sdl3-sys`) Enable a `use-openxr-sys-*` feature to alias this to `SystemId` from the `openxr-sys` crate. Otherwise it's an opaque handle.
        pub type XrSystemId = ::openxr_sys_v0_15::SystemId;
    });

    apply_cfg!(#[cfg(not(feature = "use-openxr-sys-v0-15"))] => {
        #[cfg_attr(all(feature = "nightly", doc), doc(cfg(all())))]
        /// (`sdl3-sys`) Enable a `use-openxr-sys-*` feature to alias this to `SystemId` from the `openxr-sys` crate. Otherwise it's an opaque handle.
        #[repr(transparent)]
        pub struct XrSystemId { _opaque: u64 }
    });

    apply_cfg!(#[cfg(feature = "use-openxr-sys-v0-15")] => {
        #[cfg_attr(all(feature = "nightly", doc), doc(cfg(all())))]
        /// (`sdl3-sys`) Enable a `use-openxr-sys-*` feature to alias this to `Session` from the `openxr-sys` crate. Otherwise it's an opaque handle.
        pub type XrSession = ::openxr_sys_v0_15::Session;
    });

    apply_cfg!(#[cfg(not(feature = "use-openxr-sys-v0-15"))] => {
        #[cfg_attr(all(feature = "nightly", doc), doc(cfg(all())))]
        /// (`sdl3-sys`) Enable a `use-openxr-sys-*` feature to alias this to `Session` from the `openxr-sys` crate. Otherwise it's an opaque handle.
        #[repr(transparent)]
        pub struct XrSession { _opaque: u64 }
    });

    apply_cfg!(#[cfg(feature = "use-openxr-sys-v0-15")] => {
        #[cfg_attr(all(feature = "nightly", doc), doc(cfg(all())))]
        /// (`sdl3-sys`) Enable a `use-openxr-sys-*` feature to alias this to `Swapchain` from the `openxr-sys` crate. Otherwise it's an opaque handle.
        pub type XrSwapchain = ::openxr_sys_v0_15::Swapchain;
    });

    apply_cfg!(#[cfg(not(feature = "use-openxr-sys-v0-15"))] => {
        #[cfg_attr(all(feature = "nightly", doc), doc(cfg(all())))]
        /// (`sdl3-sys`) Enable a `use-openxr-sys-*` feature to alias this to `Swapchain` from the `openxr-sys` crate. Otherwise it's an opaque handle.
        #[repr(transparent)]
        pub struct XrSwapchain { _opaque: u64 }
    });

    apply_cfg!(#[cfg(feature = "use-openxr-sys-v0-15")] => {
        #[cfg_attr(all(feature = "nightly", doc), doc(cfg(all())))]
        /// ## Notes for `sdl3-sys`
        /// Enable a `use-openxr-sys-*` feature to alias this to `SessionCreateInfo` from the `openxr-sys` crate.
        pub type XrSessionCreateInfo = ::openxr_sys_v0_15::SessionCreateInfo;
    });

    apply_cfg!(#[cfg(not(feature = "use-openxr-sys-v0-15"))] => {
/// ## Notes for `sdl3-sys`
/// Enable a `use-openxr-sys-*` feature to alias this to `SessionCreateInfo` from the `openxr-sys` crate.
#[repr(C)]
#[derive(Clone, Copy)]
#[cfg_attr(feature = "debug-impls", derive(Debug))]
pub struct XrSessionCreateInfo {
    pub r#type: XrStructureType,
    pub next: *const ::core::ffi::c_void,
}

impl ::core::default::Default for XrSessionCreateInfo {
    /// Initialize all fields to zero
    #[inline(always)]
    fn default() -> Self {
        unsafe { ::core::mem::MaybeUninit::<Self>::zeroed().assume_init() }
    }
}

    });

    apply_cfg!(#[cfg(feature = "use-openxr-sys-v0-15")] => {
        #[cfg_attr(all(feature = "nightly", doc), doc(cfg(all())))]
        /// ## Notes for `sdl3-sys`
        /// Enable a `use-openxr-sys-*` feature to alias this to `SwapchainCreateInfo` from the `openxr-sys` crate.
        pub type XrSwapchainCreateInfo = ::openxr_sys_v0_15::SwapchainCreateInfo;
    });

    apply_cfg!(#[cfg(not(feature = "use-openxr-sys-v0-15"))] => {
/// ## Notes for `sdl3-sys`
/// Enable a `use-openxr-sys-*` feature to alias this to `SwapchainCreateInfo` from the `openxr-sys` crate.
#[repr(C)]
#[derive(Clone, Copy)]
#[cfg_attr(feature = "debug-impls", derive(Debug))]
pub struct XrSwapchainCreateInfo {
    pub r#type: XrStructureType,
    pub next: *const ::core::ffi::c_void,
}

impl ::core::default::Default for XrSwapchainCreateInfo {
    /// Initialize all fields to zero
    #[inline(always)]
    fn default() -> Self {
        unsafe { ::core::mem::MaybeUninit::<Self>::zeroed().assume_init() }
    }
}

    });

    apply_cfg!(#[cfg(feature = "use-openxr-sys-v0-15")] => {
        #[cfg_attr(all(feature = "nightly", doc), doc(cfg(all())))]
        /// ## Notes for `sdl3-sys`
        /// Enable a `use-openxr-sys-*` feature to alias this to `Result` from the `openxr-sys` crate.
        ///
        /// ## Known values (`sdl3-sys`)
        /// | Associated constant | Global constant | Description |
        /// | ------------------- | --------------- | ----------- |
        /// | [`ERROR_FUNCTION_UNSUPPORTED`](XrResult::ERROR_FUNCTION_UNSUPPORTED) | [`XR_ERROR_FUNCTION_UNSUPPORTED`] | |
        /// | [`ERROR_HANDLE_INVALID`](XrResult::ERROR_HANDLE_INVALID) | [`XR_ERROR_HANDLE_INVALID`] | |
        pub type XrResult = ::openxr_sys_v0_15::Result;
    });

    apply_cfg!(#[cfg(not(feature = "use-openxr-sys-v0-15"))] => {
        /// ## Notes for `sdl3-sys`
        /// Enable a `use-openxr-sys-*` feature to alias this to `Result` from the `openxr-sys` crate.
        ///
        /// ## Known values (`sdl3-sys`)
        /// | Associated constant | Global constant | Description |
        /// | ------------------- | --------------- | ----------- |
        /// | [`ERROR_FUNCTION_UNSUPPORTED`](XrResult::ERROR_FUNCTION_UNSUPPORTED) | [`XR_ERROR_FUNCTION_UNSUPPORTED`] | |
        /// | [`ERROR_HANDLE_INVALID`](XrResult::ERROR_HANDLE_INVALID) | [`XR_ERROR_HANDLE_INVALID`] | |
        #[repr(transparent)]
        #[derive(Clone, Copy)]
        #[derive(Default)]
        #[derive(PartialEq, Eq, PartialOrd, Ord, Hash)]
        pub struct XrResult(pub ::core::ffi::c_int);

        impl ::core::cmp::PartialEq<::core::ffi::c_int> for XrResult {
            #[inline(always)]
            fn eq(&self, other: &::core::ffi::c_int) -> bool {
                &self.0 == other
            }
        }

        impl ::core::cmp::PartialEq<XrResult> for ::core::ffi::c_int {
            #[inline(always)]
            fn eq(&self, other: &XrResult) -> bool {
                self == &other.0
            }
        }

        impl From<XrResult> for ::core::ffi::c_int {
            #[inline(always)]
            fn from(value: XrResult) -> Self {
                value.0
            }
        }

        #[cfg(feature = "debug-impls")]
        impl ::core::fmt::Debug for XrResult {
            fn fmt(&self, f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
                #[allow(unreachable_patterns)]
                f.write_str(match *self {
                    Self::ERROR_FUNCTION_UNSUPPORTED => "XR_ERROR_FUNCTION_UNSUPPORTED",
        Self::ERROR_HANDLE_INVALID => "XR_ERROR_HANDLE_INVALID",

                    _ => return write!(f, "XrResult({})", self.0),
                })
            }
        }

        impl XrResult {
            pub const ERROR_FUNCTION_UNSUPPORTED: Self = Self((-7_i32 as ::core::ffi::c_int));
            pub const ERROR_HANDLE_INVALID: Self = Self((-12_i32 as ::core::ffi::c_int));
        }

        pub const XR_ERROR_FUNCTION_UNSUPPORTED: XrResult = XrResult::ERROR_FUNCTION_UNSUPPORTED;
        pub const XR_ERROR_HANDLE_INVALID: XrResult = XrResult::ERROR_HANDLE_INVALID;

        impl XrResult {
            /// Initialize a `XrResult` from a raw value.
            #[inline(always)]
            pub const fn new(value: ::core::ffi::c_int) -> Self {
                Self(value)
            }
        }

        impl XrResult {
            /// Get a copy of the inner raw value.
            #[inline(always)]
            pub const fn value(&self) -> ::core::ffi::c_int {
                self.0
            }
        }

        #[cfg(feature = "metadata")]
        impl sdl3_sys::metadata::GroupMetadata for XrResult {
            const GROUP_METADATA: &'static sdl3_sys::metadata::Group = &crate::metadata::openxr::METADATA_XrResult;
        }


    });

    pub type PFN_xrGetInstanceProcAddr = Option<unsafe extern "system" fn(XrInstance, *const ::core::ffi::c_char, *mut Option<unsafe extern "system" fn()>)>;

});

unsafe extern "C" {
    /// Creates an OpenXR session.
    ///
    /// The OpenXR system ID is pulled from the passed GPU context.
    ///
    /// ## Parameters
    /// - `device`: a GPU context.
    /// - `createinfo`: the create info for the OpenXR session, sans the system
    ///   ID.
    /// - `session`: a pointer filled in with an OpenXR session created for the
    ///   given device.
    ///
    /// ## Return value
    /// Returns the result of the call.
    ///
    /// ## Availability
    /// This function is available since SDL 3.6.0.
    ///
    /// ## See also
    /// - [`SDL_CreateGPUDeviceWithProperties`]
    pub fn SDL_CreateGPUXRSession(
        device: *mut SDL_GPUDevice,
        createinfo: *const XrSessionCreateInfo,
        session: *mut XrSession,
    ) -> XrResult;
}

unsafe extern "C" {
    /// Queries the GPU device for supported XR swapchain image formats.
    ///
    /// The returned pointer should be allocated with [`SDL_malloc()`] and will be
    /// passed to [`SDL_free()`].
    ///
    /// ## Parameters
    /// - `device`: a GPU context.
    /// - `session`: an OpenXR session created for the given device.
    /// - `num_formats`: a pointer filled with the number of supported XR
    ///   swapchain formats.
    ///
    /// ## Return value
    /// Returns a 0 terminated array of supported formats or NULL on failure; call
    ///   [`SDL_GetError()`] for more information. This should be freed with
    ///   [`SDL_free()`] when it is no longer needed.
    ///
    /// ## Availability
    /// This function is available since SDL 3.6.0.
    ///
    /// ## See also
    /// - [`SDL_CreateGPUXRSwapchain`]
    pub fn SDL_GetGPUXRSwapchainFormats(
        device: *mut SDL_GPUDevice,
        session: XrSession,
        num_formats: *mut ::core::ffi::c_int,
    ) -> *mut SDL_GPUTextureFormat;
}

unsafe extern "C" {
    /// Creates an OpenXR swapchain.
    ///
    /// The array returned via `textures` is sized according to
    /// `xrEnumerateSwapchainImages`, and thus should only be accessed via index
    /// values returned from `xrAcquireSwapchainImage`.
    ///
    /// Applications are still allowed to call `xrEnumerateSwapchainImages` on the
    /// returned XrSwapchain if they need to get the exact size of the array.
    ///
    /// ## Parameters
    /// - `device`: a GPU context.
    /// - `session`: an OpenXR session created for the given device.
    /// - `createinfo`: the create info for the OpenXR swapchain, sans the
    ///   format.
    /// - `format`: a supported format for the OpenXR swapchain.
    /// - `swapchain`: a pointer filled in with the created OpenXR swapchain.
    /// - `textures`: a pointer filled in with the array of created swapchain
    ///   images.
    ///
    /// ## Return value
    /// Returns the result of the call.
    ///
    /// ## Availability
    /// This function is available since SDL 3.6.0.
    ///
    /// ## See also
    /// - [`SDL_CreateGPUDeviceWithProperties`]
    /// - [`SDL_CreateGPUXRSession`]
    /// - [`SDL_GetGPUXRSwapchainFormats`]
    /// - [`SDL_DestroyGPUXRSwapchain`]
    pub fn SDL_CreateGPUXRSwapchain(
        device: *mut SDL_GPUDevice,
        session: XrSession,
        createinfo: *const XrSwapchainCreateInfo,
        format: SDL_GPUTextureFormat,
        swapchain: *mut XrSwapchain,
        textures: *mut *mut *mut SDL_GPUTexture,
    ) -> XrResult;
}

unsafe extern "C" {
    /// Destroys and OpenXR swapchain previously returned by
    /// [`SDL_CreateGPUXRSwapchain`].
    ///
    /// ## Parameters
    /// - `device`: a GPU context.
    /// - `swapchain`: a swapchain previously returned by
    ///   [`SDL_CreateGPUXRSwapchain`].
    /// - `swapchainImages`: an array of swapchain images returned by the same
    ///   call to [`SDL_CreateGPUXRSwapchain`].
    ///
    /// ## Return value
    /// Returns the result of the call.
    ///
    /// ## Availability
    /// This function is available since SDL 3.6.0.
    ///
    /// ## See also
    /// - [`SDL_CreateGPUDeviceWithProperties`]
    /// - [`SDL_CreateGPUXRSession`]
    /// - [`SDL_CreateGPUXRSwapchain`]
    pub fn SDL_DestroyGPUXRSwapchain(
        device: *mut SDL_GPUDevice,
        swapchain: XrSwapchain,
        swapchainImages: *mut *mut SDL_GPUTexture,
    ) -> XrResult;
}

unsafe extern "C" {
    /// Dynamically load the OpenXR loader.
    ///
    /// This can be called at any time.
    ///
    /// SDL keeps a reference count of the OpenXR loader, calling this function
    /// multiple times will increment that count, rather than loading the library
    /// multiple times.
    ///
    /// If not called, this will be implicitly called when creating a GPU device
    /// with OpenXR.
    ///
    /// This function will use the platform default OpenXR loader name, unless the
    /// [`SDL_HINT_OPENXR_LIBRARY`] hint is set.
    ///
    /// ## Return value
    /// Returns true on success or false on failure; call [`SDL_GetError()`] for more
    ///   information.
    ///
    /// ## Thread safety
    /// This function is not thread safe.
    ///
    /// ## Availability
    /// This function is available since SDL 3.6.0.
    ///
    /// ## See also
    /// - [`SDL_HINT_OPENXR_LIBRARY`]
    pub fn SDL_OpenXR_LoadLibrary() -> ::core::primitive::bool;
}

unsafe extern "C" {
    /// Unload the OpenXR loader previously loaded by [`SDL_OpenXR_LoadLibrary`].
    ///
    /// SDL keeps a reference count of the OpenXR loader, calling this function
    /// will decrement that count. Once the reference count reaches zero, the
    /// library is unloaded.
    ///
    /// ## Thread safety
    /// This function is not thread safe.
    ///
    /// ## Availability
    /// This function is available since SDL 3.6.0.
    pub fn SDL_OpenXR_UnloadLibrary();
}

unsafe extern "C" {
    /// Get the address of the `xrGetInstanceProcAddr` function.
    ///
    /// This should be called after either calling [`SDL_OpenXR_LoadLibrary()`] or
    /// creating an OpenXR [`SDL_GPUDevice`].
    ///
    /// The actual type of the returned function pointer is
    /// PFN_xrGetInstanceProcAddr, but that isn't always available. You should
    /// include the OpenXR headers before this header, or cast the return value of
    /// this function to the correct type.
    ///
    /// ## Return value
    /// Returns the function pointer for `xrGetInstanceProcAddr` or NULL on
    ///   failure; call [`SDL_GetError()`] for more information.
    ///
    /// ## Availability
    /// This function is available since SDL 3.6.0.
    pub fn SDL_OpenXR_GetXrGetInstanceProcAddr() -> PFN_xrGetInstanceProcAddr;
}

#[cfg(doc)]
use crate::everything::*;
