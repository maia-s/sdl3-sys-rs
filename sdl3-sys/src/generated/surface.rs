//! SDL surfaces are buffers of pixels in system RAM. These are useful for
//! passing around and manipulating images that are not stored in GPU memory.
//!
//! [`SDL_Surface`] makes serious efforts to manage images in various formats, and
//! provides a reasonable toolbox for transforming the data, including copying
//! between surfaces, filling rectangles in the image data, etc.
//!
//! There is also a simple .bmp loader, [`SDL_LoadBMP()`], a simple .png loader,
//! [`SDL_LoadPNG()`], and a simple .jpg loader, [`SDL_LoadJPG()`]. SDL itself does not
//! provide loaders for other file formats, but there are several excellent
//! external libraries that do, including its own satellite library,
//! [SDL_image](https://wiki.libsdl.org/SDL3_image)
//! .
//!
//! In general these functions are thread-safe in that they can be called on
//! different threads with different surfaces. You should not try to modify any
//! surface from two threads simultaneously.

use super::stdinc::*;

use super::error::*;

use super::blendmode::*;

use super::pixels::*;

use super::properties::*;

use super::rect::*;

use super::iostream::*;

/// The flags on an [`SDL_Surface`].
///
/// These are generally considered read-only.
///
/// ## Availability
/// This datatype is available since SDL 3.2.0.
///
/// ## Known values (`sdl3-sys`)
/// | Associated constant | Global constant | Description |
/// | ------------------- | --------------- | ----------- |
/// | [`PREALLOCATED`](SDL_SurfaceFlags::PREALLOCATED) | [`SDL_SURFACE_PREALLOCATED`] | Surface uses preallocated pixel memory |
/// | [`LOCK_NEEDED`](SDL_SurfaceFlags::LOCK_NEEDED) | [`SDL_SURFACE_LOCK_NEEDED`] | Surface needs to be locked to access pixels |
/// | [`LOCKED`](SDL_SurfaceFlags::LOCKED) | [`SDL_SURFACE_LOCKED`] | Surface is currently locked |
/// | [`SIMD_ALIGNED`](SDL_SurfaceFlags::SIMD_ALIGNED) | [`SDL_SURFACE_SIMD_ALIGNED`] | Surface uses pixel memory allocated with [`SDL_aligned_alloc()`] |
#[repr(transparent)]
#[derive(Clone, Copy, Default, PartialEq, Eq, Hash)]
pub struct SDL_SurfaceFlags(pub Uint32);

impl ::core::cmp::PartialEq<Uint32> for SDL_SurfaceFlags {
    #[inline(always)]
    fn eq(&self, other: &Uint32) -> bool {
        &self.0 == other
    }
}

impl ::core::cmp::PartialEq<SDL_SurfaceFlags> for Uint32 {
    #[inline(always)]
    fn eq(&self, other: &SDL_SurfaceFlags) -> bool {
        self == &other.0
    }
}

impl From<SDL_SurfaceFlags> for Uint32 {
    #[inline(always)]
    fn from(value: SDL_SurfaceFlags) -> Self {
        value.0
    }
}

#[cfg(feature = "debug-impls")]
impl ::core::fmt::Debug for SDL_SurfaceFlags {
    fn fmt(&self, f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
        let mut first = true;
        let all_bits = 0;
        write!(f, "SDL_SurfaceFlags(")?;
        let all_bits = all_bits | Self::PREALLOCATED.0;
        if (Self::PREALLOCATED != 0 || self.0 == 0)
            && *self & Self::PREALLOCATED == Self::PREALLOCATED
        {
            if !first {
                write!(f, " | ")?;
            }
            first = false;
            write!(f, "PREALLOCATED")?;
        }
        let all_bits = all_bits | Self::LOCK_NEEDED.0;
        if (Self::LOCK_NEEDED != 0 || self.0 == 0) && *self & Self::LOCK_NEEDED == Self::LOCK_NEEDED
        {
            if !first {
                write!(f, " | ")?;
            }
            first = false;
            write!(f, "LOCK_NEEDED")?;
        }
        let all_bits = all_bits | Self::LOCKED.0;
        if (Self::LOCKED != 0 || self.0 == 0) && *self & Self::LOCKED == Self::LOCKED {
            if !first {
                write!(f, " | ")?;
            }
            first = false;
            write!(f, "LOCKED")?;
        }
        let all_bits = all_bits | Self::SIMD_ALIGNED.0;
        if (Self::SIMD_ALIGNED != 0 || self.0 == 0)
            && *self & Self::SIMD_ALIGNED == Self::SIMD_ALIGNED
        {
            if !first {
                write!(f, " | ")?;
            }
            first = false;
            write!(f, "SIMD_ALIGNED")?;
        }

        if self.0 & !all_bits != 0 {
            if !first {
                write!(f, " | ")?;
            }
            write!(f, "{:#x}", self.0)?;
        } else if first {
            write!(f, "0")?;
        }
        write!(f, ")")
    }
}

impl ::core::ops::BitAnd for SDL_SurfaceFlags {
    type Output = Self;

    #[inline(always)]
    fn bitand(self, rhs: Self) -> Self::Output {
        Self(self.0 & rhs.0)
    }
}

impl ::core::ops::BitAndAssign for SDL_SurfaceFlags {
    #[inline(always)]
    fn bitand_assign(&mut self, rhs: Self) {
        self.0 &= rhs.0;
    }
}

impl ::core::ops::BitOr for SDL_SurfaceFlags {
    type Output = Self;

    #[inline(always)]
    fn bitor(self, rhs: Self) -> Self::Output {
        Self(self.0 | rhs.0)
    }
}

impl ::core::ops::BitOrAssign for SDL_SurfaceFlags {
    #[inline(always)]
    fn bitor_assign(&mut self, rhs: Self) {
        self.0 |= rhs.0;
    }
}

impl ::core::ops::BitXor for SDL_SurfaceFlags {
    type Output = Self;

    #[inline(always)]
    fn bitxor(self, rhs: Self) -> Self::Output {
        Self(self.0 ^ rhs.0)
    }
}

impl ::core::ops::BitXorAssign for SDL_SurfaceFlags {
    #[inline(always)]
    fn bitxor_assign(&mut self, rhs: Self) {
        self.0 ^= rhs.0;
    }
}

impl ::core::ops::Not for SDL_SurfaceFlags {
    type Output = Self;

    #[inline(always)]
    fn not(self) -> Self::Output {
        Self(!self.0)
    }
}

impl SDL_SurfaceFlags {
    /// Surface uses preallocated pixel memory
    pub const PREALLOCATED: Self = Self((0x00000001 as Uint32));
    /// Surface needs to be locked to access pixels
    pub const LOCK_NEEDED: Self = Self((0x00000002 as Uint32));
    /// Surface is currently locked
    pub const LOCKED: Self = Self((0x00000004 as Uint32));
    /// Surface uses pixel memory allocated with [`SDL_aligned_alloc()`]
    pub const SIMD_ALIGNED: Self = Self((0x00000008 as Uint32));
}

/// Surface uses preallocated pixel memory
pub const SDL_SURFACE_PREALLOCATED: SDL_SurfaceFlags = SDL_SurfaceFlags::PREALLOCATED;
/// Surface needs to be locked to access pixels
pub const SDL_SURFACE_LOCK_NEEDED: SDL_SurfaceFlags = SDL_SurfaceFlags::LOCK_NEEDED;
/// Surface is currently locked
pub const SDL_SURFACE_LOCKED: SDL_SurfaceFlags = SDL_SurfaceFlags::LOCKED;
/// Surface uses pixel memory allocated with [`SDL_aligned_alloc()`]
pub const SDL_SURFACE_SIMD_ALIGNED: SDL_SurfaceFlags = SDL_SurfaceFlags::SIMD_ALIGNED;

impl SDL_SurfaceFlags {
    /// Initialize a `SDL_SurfaceFlags` from a raw value.
    #[inline(always)]
    pub const fn new(value: Uint32) -> Self {
        Self(value)
    }
}

impl SDL_SurfaceFlags {
    /// Get a copy of the inner raw value.
    #[inline(always)]
    pub const fn value(&self) -> Uint32 {
        self.0
    }
}

#[cfg(feature = "metadata")]
impl sdl3_sys::metadata::GroupMetadata for SDL_SurfaceFlags {
    const GROUP_METADATA: &'static sdl3_sys::metadata::Group =
        &crate::metadata::surface::METADATA_SDL_SurfaceFlags;
}

/// The scaling mode.
///
/// ## Availability
/// This enum is available since SDL 3.2.0.
///
/// ## Known values (`sdl3-sys`)
/// | Associated constant | Global constant | Description |
/// | ------------------- | --------------- | ----------- |
/// | [`INVALID`](SDL_ScaleMode::INVALID) | [`SDL_SCALEMODE_INVALID`] | |
/// | [`NEAREST`](SDL_ScaleMode::NEAREST) | [`SDL_SCALEMODE_NEAREST`] | nearest pixel sampling |
/// | [`LINEAR`](SDL_ScaleMode::LINEAR) | [`SDL_SCALEMODE_LINEAR`] | linear filtering |
/// | [`PIXELART`](SDL_ScaleMode::PIXELART) | [`SDL_SCALEMODE_PIXELART`] | nearest pixel sampling with improved scaling for pixel art, available since SDL 3.4.0 |
#[repr(transparent)]
#[derive(Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct SDL_ScaleMode(pub ::core::ffi::c_int);

impl ::core::cmp::PartialEq<::core::ffi::c_int> for SDL_ScaleMode {
    #[inline(always)]
    fn eq(&self, other: &::core::ffi::c_int) -> bool {
        &self.0 == other
    }
}

impl ::core::cmp::PartialEq<SDL_ScaleMode> for ::core::ffi::c_int {
    #[inline(always)]
    fn eq(&self, other: &SDL_ScaleMode) -> bool {
        self == &other.0
    }
}

impl From<SDL_ScaleMode> for ::core::ffi::c_int {
    #[inline(always)]
    fn from(value: SDL_ScaleMode) -> Self {
        value.0
    }
}

#[cfg(feature = "debug-impls")]
impl ::core::fmt::Debug for SDL_ScaleMode {
    fn fmt(&self, f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
        #[allow(unreachable_patterns)]
        f.write_str(match *self {
            Self::INVALID => "SDL_SCALEMODE_INVALID",
            Self::NEAREST => "SDL_SCALEMODE_NEAREST",
            Self::LINEAR => "SDL_SCALEMODE_LINEAR",
            Self::PIXELART => "SDL_SCALEMODE_PIXELART",

            _ => return write!(f, "SDL_ScaleMode({})", self.0),
        })
    }
}

impl SDL_ScaleMode {
    pub const INVALID: Self = Self((-1_i32 as ::core::ffi::c_int));
    /// nearest pixel sampling
    pub const NEAREST: Self = Self((0_i32 as ::core::ffi::c_int));
    /// linear filtering
    pub const LINEAR: Self = Self((1_i32 as ::core::ffi::c_int));
    /// nearest pixel sampling with improved scaling for pixel art, available since SDL 3.4.0
    pub const PIXELART: Self = Self((2_i32 as ::core::ffi::c_int));
}

pub const SDL_SCALEMODE_INVALID: SDL_ScaleMode = SDL_ScaleMode::INVALID;
/// nearest pixel sampling
pub const SDL_SCALEMODE_NEAREST: SDL_ScaleMode = SDL_ScaleMode::NEAREST;
/// linear filtering
pub const SDL_SCALEMODE_LINEAR: SDL_ScaleMode = SDL_ScaleMode::LINEAR;
/// nearest pixel sampling with improved scaling for pixel art, available since SDL 3.4.0
pub const SDL_SCALEMODE_PIXELART: SDL_ScaleMode = SDL_ScaleMode::PIXELART;

impl SDL_ScaleMode {
    /// Initialize a `SDL_ScaleMode` from a raw value.
    #[inline(always)]
    pub const fn new(value: ::core::ffi::c_int) -> Self {
        Self(value)
    }
}

impl SDL_ScaleMode {
    /// Get a copy of the inner raw value.
    #[inline(always)]
    pub const fn value(&self) -> ::core::ffi::c_int {
        self.0
    }
}

#[cfg(feature = "metadata")]
impl sdl3_sys::metadata::GroupMetadata for SDL_ScaleMode {
    const GROUP_METADATA: &'static sdl3_sys::metadata::Group =
        &crate::metadata::surface::METADATA_SDL_ScaleMode;
}

/// The flip mode.
///
/// ## Availability
/// This enum is available since SDL 3.2.0.
///
/// ## Known values (`sdl3-sys`)
/// | Associated constant | Global constant | Description |
/// | ------------------- | --------------- | ----------- |
/// | [`NONE`](SDL_FlipMode::NONE) | [`SDL_FLIP_NONE`] | Do not flip |
/// | [`HORIZONTAL`](SDL_FlipMode::HORIZONTAL) | [`SDL_FLIP_HORIZONTAL`] | flip horizontally |
/// | [`VERTICAL`](SDL_FlipMode::VERTICAL) | [`SDL_FLIP_VERTICAL`] | flip vertically |
/// | [`HORIZONTAL_AND_VERTICAL`](SDL_FlipMode::HORIZONTAL_AND_VERTICAL) | [`SDL_FLIP_HORIZONTAL_AND_VERTICAL`] | flip horizontally and vertically (not a diagonal flip) |
#[repr(transparent)]
#[derive(Clone, Copy, Default, PartialEq, Eq, Hash)]
pub struct SDL_FlipMode(pub ::core::ffi::c_int);

impl ::core::cmp::PartialEq<::core::ffi::c_int> for SDL_FlipMode {
    #[inline(always)]
    fn eq(&self, other: &::core::ffi::c_int) -> bool {
        &self.0 == other
    }
}

impl ::core::cmp::PartialEq<SDL_FlipMode> for ::core::ffi::c_int {
    #[inline(always)]
    fn eq(&self, other: &SDL_FlipMode) -> bool {
        self == &other.0
    }
}

impl From<SDL_FlipMode> for ::core::ffi::c_int {
    #[inline(always)]
    fn from(value: SDL_FlipMode) -> Self {
        value.0
    }
}

#[cfg(feature = "debug-impls")]
impl ::core::fmt::Debug for SDL_FlipMode {
    fn fmt(&self, f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
        let mut first = true;
        let all_bits = 0;
        write!(f, "SDL_FlipMode(")?;
        let all_bits = all_bits | Self::NONE.0;
        if (Self::NONE != 0 || self.0 == 0) && *self & Self::NONE == Self::NONE {
            if !first {
                write!(f, " | ")?;
            }
            first = false;
            write!(f, "NONE")?;
        }
        let all_bits = all_bits | Self::HORIZONTAL.0;
        if (Self::HORIZONTAL != 0 || self.0 == 0) && *self & Self::HORIZONTAL == Self::HORIZONTAL {
            if !first {
                write!(f, " | ")?;
            }
            first = false;
            write!(f, "HORIZONTAL")?;
        }
        let all_bits = all_bits | Self::VERTICAL.0;
        if (Self::VERTICAL != 0 || self.0 == 0) && *self & Self::VERTICAL == Self::VERTICAL {
            if !first {
                write!(f, " | ")?;
            }
            first = false;
            write!(f, "VERTICAL")?;
        }
        let all_bits = all_bits | Self::HORIZONTAL_AND_VERTICAL.0;
        if (Self::HORIZONTAL_AND_VERTICAL != 0 || self.0 == 0)
            && *self & Self::HORIZONTAL_AND_VERTICAL == Self::HORIZONTAL_AND_VERTICAL
        {
            if !first {
                write!(f, " | ")?;
            }
            first = false;
            write!(f, "HORIZONTAL_AND_VERTICAL")?;
        }

        if self.0 & !all_bits != 0 {
            if !first {
                write!(f, " | ")?;
            }
            write!(f, "{:#x}", self.0)?;
        } else if first {
            write!(f, "0")?;
        }
        write!(f, ")")
    }
}

impl ::core::ops::BitAnd for SDL_FlipMode {
    type Output = Self;

    #[inline(always)]
    fn bitand(self, rhs: Self) -> Self::Output {
        Self(self.0 & rhs.0)
    }
}

impl ::core::ops::BitAndAssign for SDL_FlipMode {
    #[inline(always)]
    fn bitand_assign(&mut self, rhs: Self) {
        self.0 &= rhs.0;
    }
}

impl ::core::ops::BitOr for SDL_FlipMode {
    type Output = Self;

    #[inline(always)]
    fn bitor(self, rhs: Self) -> Self::Output {
        Self(self.0 | rhs.0)
    }
}

impl ::core::ops::BitOrAssign for SDL_FlipMode {
    #[inline(always)]
    fn bitor_assign(&mut self, rhs: Self) {
        self.0 |= rhs.0;
    }
}

impl ::core::ops::BitXor for SDL_FlipMode {
    type Output = Self;

    #[inline(always)]
    fn bitxor(self, rhs: Self) -> Self::Output {
        Self(self.0 ^ rhs.0)
    }
}

impl ::core::ops::BitXorAssign for SDL_FlipMode {
    #[inline(always)]
    fn bitxor_assign(&mut self, rhs: Self) {
        self.0 ^= rhs.0;
    }
}

impl ::core::ops::Not for SDL_FlipMode {
    type Output = Self;

    #[inline(always)]
    fn not(self) -> Self::Output {
        Self(!self.0)
    }
}

impl SDL_FlipMode {
    /// Do not flip
    pub const NONE: Self = Self((0 as ::core::ffi::c_int));
    /// flip horizontally
    pub const HORIZONTAL: Self = Self((1 as ::core::ffi::c_int));
    /// flip vertically
    pub const VERTICAL: Self = Self((2 as ::core::ffi::c_int));
    /// flip horizontally and vertically (not a diagonal flip)
    pub const HORIZONTAL_AND_VERTICAL: Self = Self((SDL_FLIP_HORIZONTAL.0 | SDL_FLIP_VERTICAL.0));
}

/// Do not flip
pub const SDL_FLIP_NONE: SDL_FlipMode = SDL_FlipMode::NONE;
/// flip horizontally
pub const SDL_FLIP_HORIZONTAL: SDL_FlipMode = SDL_FlipMode::HORIZONTAL;
/// flip vertically
pub const SDL_FLIP_VERTICAL: SDL_FlipMode = SDL_FlipMode::VERTICAL;
/// flip horizontally and vertically (not a diagonal flip)
pub const SDL_FLIP_HORIZONTAL_AND_VERTICAL: SDL_FlipMode = SDL_FlipMode::HORIZONTAL_AND_VERTICAL;

impl SDL_FlipMode {
    /// Initialize a `SDL_FlipMode` from a raw value.
    #[inline(always)]
    pub const fn new(value: ::core::ffi::c_int) -> Self {
        Self(value)
    }
}

impl SDL_FlipMode {
    /// Get a copy of the inner raw value.
    #[inline(always)]
    pub const fn value(&self) -> ::core::ffi::c_int {
        self.0
    }
}

#[cfg(feature = "metadata")]
impl sdl3_sys::metadata::GroupMetadata for SDL_FlipMode {
    const GROUP_METADATA: &'static sdl3_sys::metadata::Group =
        &crate::metadata::surface::METADATA_SDL_FlipMode;
}

/// A collection of pixels used in software blitting.
///
/// Pixels are arranged in memory in rows, with the top row first. Each row
/// occupies an amount of memory given by the pitch (sometimes known as the row
/// stride in non-SDL APIs).
///
/// Within each row, pixels are arranged from left to right until the width is
/// reached. Each pixel occupies a number of bits appropriate for its format,
/// with most formats representing each pixel as one or more whole bytes (in
/// some indexed formats, instead multiple pixels are packed into each byte),
/// and a byte order given by the format. After encoding all pixels, any
/// remaining bytes to reach the pitch are used as padding to reach a desired
/// alignment, and have undefined contents.
///
/// When a surface holds YUV format data, the planes are assumed to be
/// contiguous without padding between them, e.g. a 32x32 surface in NV12
/// format with a pitch of 32 would consist of 32x32 bytes of Y plane followed
/// by 32x16 bytes of UV plane.
///
/// When a surface holds MJPG format data, pixels points at the compressed JPEG
/// image and pitch is the length of that data.
///
/// ## Availability
/// This struct is available since SDL 3.2.0.
///
/// ## See also
/// - [`SDL_CreateSurface`]
/// - [`SDL_DestroySurface`]
#[repr(C)]
#[cfg_attr(feature = "debug-impls", derive(Debug))]
pub struct SDL_Surface {
    /// The flags of the surface, read-only
    pub flags: SDL_SurfaceFlags,
    /// The format of the surface, read-only
    pub format: SDL_PixelFormat,
    /// The width of the surface, read-only.
    pub w: ::core::ffi::c_int,
    /// The height of the surface, read-only.
    pub h: ::core::ffi::c_int,
    /// The distance in bytes between rows of pixels, read-only
    pub pitch: ::core::ffi::c_int,
    /// A pointer to the pixels of the surface, the pixels are writeable if non-NULL
    pub pixels: *mut ::core::ffi::c_void,
    /// Application reference count, used when freeing surface
    pub refcount: ::core::ffi::c_int,
    /// Reserved for internal use
    pub reserved: *mut ::core::ffi::c_void,
    #[doc(hidden)]
    __non_exhaustive: ::sdl3_sys::NonExhaustive,
}

/// Evaluates to true if the surface needs to be locked before access.
///
/// ## Availability
/// This macro is available since SDL 3.2.0.
#[inline(always)]
pub const unsafe fn SDL_MUSTLOCK(S: *const SDL_Surface) -> ::core::primitive::bool {
    ((unsafe { (&raw const (*S).flags).read() }.0 & SDL_SURFACE_LOCK_NEEDED.0)
        == SDL_SURFACE_LOCK_NEEDED.0)
}

unsafe extern "C" {
    /// Allocate a new surface with a specific pixel format.
    ///
    /// The pixels of the new surface are initialized to zero.
    ///
    /// ## Parameters
    /// - `width`: the width of the surface.
    /// - `height`: the height of the surface.
    /// - `format`: the [`SDL_PixelFormat`] for the new surface's pixel format.
    ///
    /// ## Return value
    /// Returns the new [`SDL_Surface`] structure that is created or NULL on failure;
    ///   call [`SDL_GetError()`] for more information.
    ///
    /// ## Thread safety
    /// It is safe to call this function from any thread.
    ///
    /// ## Availability
    /// This function is available since SDL 3.2.0.
    ///
    /// ## See also
    /// - [`SDL_CreateSurfaceFrom`]
    /// - [`SDL_DestroySurface`]
    pub fn SDL_CreateSurface(
        width: ::core::ffi::c_int,
        height: ::core::ffi::c_int,
        format: SDL_PixelFormat,
    ) -> *mut SDL_Surface;
}

unsafe extern "C" {
    /// Allocate a new surface with a specific pixel format and existing pixel
    /// data.
    ///
    /// No copy is made of the pixel data. Pixel data is not managed automatically;
    /// you must free the surface before you free the pixel data.
    ///
    /// Pitch is the offset in bytes from one row of pixels to the next, e.g.
    /// `(width * 4)` for [`SDL_PIXELFORMAT_RGBA8888`].
    ///
    /// You may pass NULL for pixels and 0 for pitch to create a surface that you
    /// will fill in with valid values later.
    ///
    /// ## Parameters
    /// - `width`: the width of the surface.
    /// - `height`: the height of the surface.
    /// - `format`: the [`SDL_PixelFormat`] for the new surface's pixel format.
    /// - `pixels`: a pointer to existing pixel data.
    /// - `pitch`: the number of bytes between each row, including padding.
    ///
    /// ## Return value
    /// Returns the new [`SDL_Surface`] structure that is created or NULL on failure;
    ///   call [`SDL_GetError()`] for more information.
    ///
    /// ## Thread safety
    /// It is safe to call this function from any thread.
    ///
    /// ## Availability
    /// This function is available since SDL 3.2.0.
    ///
    /// ## See also
    /// - [`SDL_CreateSurface`]
    /// - [`SDL_DestroySurface`]
    pub fn SDL_CreateSurfaceFrom(
        width: ::core::ffi::c_int,
        height: ::core::ffi::c_int,
        format: SDL_PixelFormat,
        pixels: *mut ::core::ffi::c_void,
        pitch: ::core::ffi::c_int,
    ) -> *mut SDL_Surface;
}

unsafe extern "C" {
    /// Free a surface.
    ///
    /// It is safe to pass NULL to this function.
    ///
    /// ## Parameters
    /// - `surface`: the [`SDL_Surface`] to free.
    ///
    /// ## Thread safety
    /// No other thread should be using the surface when it is freed.
    ///
    /// ## Availability
    /// This function is available since SDL 3.2.0.
    ///
    /// ## See also
    /// - [`SDL_CreateSurface`]
    /// - [`SDL_CreateSurfaceFrom`]
    pub fn SDL_DestroySurface(surface: *mut SDL_Surface);
}

unsafe extern "C" {
    /// Get the properties associated with a surface.
    ///
    /// The following properties are understood by SDL:
    ///
    /// - [`SDL_PROP_SURFACE_SDR_WHITE_POINT_FLOAT`]\: for HDR10 and floating point
    ///   surfaces, this defines the value of 100% diffuse white, with higher
    ///   values being displayed in the High Dynamic Range headroom. This defaults
    ///   to 203 for HDR10 surfaces and 1.0 for floating point surfaces.
    /// - [`SDL_PROP_SURFACE_HDR_HEADROOM_FLOAT`]\: for HDR10 and floating point
    ///   surfaces, this defines the maximum dynamic range used by the content, in
    ///   terms of the SDR white point. This defaults to 0.0, which disables tone
    ///   mapping.
    /// - [`SDL_PROP_SURFACE_TONEMAP_OPERATOR_STRING`]\: the tone mapping operator
    ///   used when compressing from a surface with high dynamic range to another
    ///   with lower dynamic range. Currently this supports "chrome", which uses
    ///   the same tone mapping that Chrome uses for HDR content, the form "*=N",
    ///   where N is a floating point scale factor applied in linear space, and
    ///   "none", which disables tone mapping. This defaults to "chrome".
    /// - [`SDL_PROP_SURFACE_HOTSPOT_X_NUMBER`]\: the hotspot pixel offset from the
    ///   left edge of the image, if this surface is being used as a cursor.
    /// - [`SDL_PROP_SURFACE_HOTSPOT_Y_NUMBER`]\: the hotspot pixel offset from the
    ///   top edge of the image, if this surface is being used as a cursor.
    /// - [`SDL_PROP_SURFACE_ROTATION_FLOAT`]\: the number of degrees a surface's data
    ///   is meant to be rotated clockwise to make the image right-side up. Default
    ///   0. This is used by the camera API, if a mobile device is oriented
    ///   differently than what its camera provides (i.e. - the camera always
    ///   provides portrait images but the phone is being held in landscape
    ///   orientation). Since SDL 3.4.0.
    ///
    /// ## Parameters
    /// - `surface`: the [`SDL_Surface`] structure to query.
    ///
    /// ## Return value
    /// Returns a valid property ID on success or 0 on failure; call
    ///   [`SDL_GetError()`] for more information.
    ///
    /// ## Thread safety
    /// It is safe to call this function from any thread.
    ///
    /// ## Availability
    /// This function is available since SDL 3.2.0.
    pub fn SDL_GetSurfaceProperties(surface: *mut SDL_Surface) -> SDL_PropertiesID;
}

pub const SDL_PROP_SURFACE_SDR_WHITE_POINT_FLOAT: *const ::core::ffi::c_char =
    c"SDL.surface.SDR_white_point".as_ptr();

pub const SDL_PROP_SURFACE_HDR_HEADROOM_FLOAT: *const ::core::ffi::c_char =
    c"SDL.surface.HDR_headroom".as_ptr();

pub const SDL_PROP_SURFACE_TONEMAP_OPERATOR_STRING: *const ::core::ffi::c_char =
    c"SDL.surface.tonemap".as_ptr();

pub const SDL_PROP_SURFACE_HOTSPOT_X_NUMBER: *const ::core::ffi::c_char =
    c"SDL.surface.hotspot.x".as_ptr();

pub const SDL_PROP_SURFACE_HOTSPOT_Y_NUMBER: *const ::core::ffi::c_char =
    c"SDL.surface.hotspot.y".as_ptr();

pub const SDL_PROP_SURFACE_ROTATION_FLOAT: *const ::core::ffi::c_char =
    c"SDL.surface.rotation".as_ptr();

unsafe extern "C" {
    /// Set the colorspace used by a surface.
    ///
    /// Setting the colorspace doesn't change the pixels, only how they are
    /// interpreted in color operations.
    ///
    /// ## Parameters
    /// - `surface`: the [`SDL_Surface`] structure to update.
    /// - `colorspace`: an [`SDL_Colorspace`] value describing the surface
    ///   colorspace.
    ///
    /// ## Return value
    /// Returns true on success or false on failure; call [`SDL_GetError()`] for more
    ///   information.
    ///
    /// ## Thread safety
    /// This function can be called on different threads with
    ///   different surfaces.
    ///
    /// ## Availability
    /// This function is available since SDL 3.2.0.
    ///
    /// ## See also
    /// - [`SDL_GetSurfaceColorspace`]
    pub fn SDL_SetSurfaceColorspace(
        surface: *mut SDL_Surface,
        colorspace: SDL_Colorspace,
    ) -> ::core::primitive::bool;
}

unsafe extern "C" {
    /// Get the colorspace used by a surface.
    ///
    /// The colorspace defaults to [`SDL_COLORSPACE_SRGB_LINEAR`] for floating point
    /// formats, [`SDL_COLORSPACE_HDR10`] for 10-bit formats, [`SDL_COLORSPACE_SRGB`] for
    /// other RGB surfaces, and [`SDL_COLORSPACE_BT601_LIMITED`] for YUV surfaces.
    ///
    /// ## Parameters
    /// - `surface`: the [`SDL_Surface`] structure to query.
    ///
    /// ## Return value
    /// Returns the colorspace used by the surface, or [`SDL_COLORSPACE_UNKNOWN`] if
    ///   the surface is NULL.
    ///
    /// ## Thread safety
    /// This function can be called on different threads with
    ///   different surfaces.
    ///
    /// ## Availability
    /// This function is available since SDL 3.2.0.
    ///
    /// ## See also
    /// - [`SDL_SetSurfaceColorspace`]
    pub fn SDL_GetSurfaceColorspace(surface: *mut SDL_Surface) -> SDL_Colorspace;
}

unsafe extern "C" {
    /// Create a palette and associate it with a surface.
    ///
    /// This function creates a palette compatible with the provided surface. The
    /// palette is then returned for you to modify, and the surface will
    /// automatically use the new palette in future operations. You do not need to
    /// destroy the returned palette, it will be freed when the reference count
    /// reaches 0, usually when the surface is destroyed.
    ///
    /// Bitmap surfaces (with format [`SDL_PIXELFORMAT_INDEX1LSB`] or
    /// [`SDL_PIXELFORMAT_INDEX1MSB`]) will have the palette initialized with 0 as
    /// white and 1 as black. Other surfaces will get a palette initialized with
    /// white in every entry.
    ///
    /// If this function is called for a surface that already has a palette, a new
    /// palette will be created to replace it.
    ///
    /// ## Parameters
    /// - `surface`: the [`SDL_Surface`] structure to update.
    ///
    /// ## Return value
    /// Returns a new [`SDL_Palette`] structure on success or NULL on failure (e.g. if
    ///   the surface didn't have an index format); call [`SDL_GetError()`] for
    ///   more information.
    ///
    /// ## Thread safety
    /// This function can be called on different threads with
    ///   different surfaces.
    ///
    /// ## Availability
    /// This function is available since SDL 3.2.0.
    ///
    /// ## See also
    /// - [`SDL_SetPaletteColors`]
    pub fn SDL_CreateSurfacePalette(surface: *mut SDL_Surface) -> *mut SDL_Palette;
}

unsafe extern "C" {
    /// Set the palette used by a surface.
    ///
    /// Setting the palette keeps an internal reference to the palette, which can
    /// be safely destroyed afterwards.
    ///
    /// A single palette can be shared with many surfaces.
    ///
    /// ## Parameters
    /// - `surface`: the [`SDL_Surface`] structure to update.
    /// - `palette`: the [`SDL_Palette`] structure to use.
    ///
    /// ## Return value
    /// Returns true on success or false on failure; call [`SDL_GetError()`] for more
    ///   information.
    ///
    /// ## Thread safety
    /// This function can be called on different threads with
    ///   different surfaces.
    ///
    /// ## Availability
    /// This function is available since SDL 3.2.0.
    ///
    /// ## See also
    /// - [`SDL_CreatePalette`]
    /// - [`SDL_GetSurfacePalette`]
    pub fn SDL_SetSurfacePalette(
        surface: *mut SDL_Surface,
        palette: *mut SDL_Palette,
    ) -> ::core::primitive::bool;
}

unsafe extern "C" {
    /// Get the palette used by a surface.
    ///
    /// ## Parameters
    /// - `surface`: the [`SDL_Surface`] structure to query.
    ///
    /// ## Return value
    /// Returns a pointer to the palette used by the surface, or NULL if there is
    ///   no palette used.
    ///
    /// ## Thread safety
    /// It is safe to call this function from any thread.
    ///
    /// ## Availability
    /// This function is available since SDL 3.2.0.
    ///
    /// ## See also
    /// - [`SDL_SetSurfacePalette`]
    pub fn SDL_GetSurfacePalette(surface: *mut SDL_Surface) -> *mut SDL_Palette;
}

unsafe extern "C" {
    /// Add an alternate version of a surface.
    ///
    /// This function adds an alternate version of this surface, usually used for
    /// content with high DPI representations like cursors or icons. The size,
    /// format, and content do not need to match the original surface, and these
    /// alternate versions will not be updated when the original surface changes.
    ///
    /// This function adds a reference to the alternate version, so you should call
    /// [`SDL_DestroySurface()`] on the image after this call.
    ///
    /// ## Parameters
    /// - `surface`: the [`SDL_Surface`] structure to update.
    /// - `image`: a pointer to an alternate [`SDL_Surface`] to associate with this
    ///   surface.
    ///
    /// ## Return value
    /// Returns true on success or false on failure; call [`SDL_GetError()`] for more
    ///   information.
    ///
    /// ## Thread safety
    /// This function can be called on different threads with
    ///   different surfaces.
    ///
    /// ## Availability
    /// This function is available since SDL 3.2.0.
    ///
    /// ## See also
    /// - [`SDL_RemoveSurfaceAlternateImages`]
    /// - [`SDL_GetSurfaceImages`]
    /// - [`SDL_SurfaceHasAlternateImages`]
    pub fn SDL_AddSurfaceAlternateImage(
        surface: *mut SDL_Surface,
        image: *mut SDL_Surface,
    ) -> ::core::primitive::bool;
}

unsafe extern "C" {
    /// Return whether a surface has alternate versions available.
    ///
    /// ## Parameters
    /// - `surface`: the [`SDL_Surface`] structure to query.
    ///
    /// ## Return value
    /// Returns true if alternate versions are available or false otherwise.
    ///
    /// ## Thread safety
    /// It is safe to call this function from any thread.
    ///
    /// ## Availability
    /// This function is available since SDL 3.2.0.
    ///
    /// ## See also
    /// - [`SDL_AddSurfaceAlternateImage`]
    /// - [`SDL_RemoveSurfaceAlternateImages`]
    /// - [`SDL_GetSurfaceImages`]
    pub fn SDL_SurfaceHasAlternateImages(surface: *mut SDL_Surface) -> ::core::primitive::bool;
}

unsafe extern "C" {
    /// Get an array including all versions of a surface.
    ///
    /// This returns all versions of a surface, with the surface being queried as
    /// the first element in the returned array.
    ///
    /// Freeing the array of surfaces does not affect the surfaces in the array.
    /// They are still referenced by the surface being queried and will be cleaned
    /// up normally.
    ///
    /// ## Parameters
    /// - `surface`: the [`SDL_Surface`] structure to query.
    /// - `count`: a pointer filled in with the number of surface pointers
    ///   returned, may be NULL.
    ///
    /// ## Return value
    /// Returns a NULL terminated array of [`SDL_Surface`] pointers or NULL on
    ///   failure; call [`SDL_GetError()`] for more information. This should be
    ///   freed with [`SDL_free()`] when it is no longer needed.
    ///
    /// ## Thread safety
    /// This function can be called on different threads with
    ///   different surfaces.
    ///
    /// ## Availability
    /// This function is available since SDL 3.2.0.
    ///
    /// ## See also
    /// - [`SDL_AddSurfaceAlternateImage`]
    /// - [`SDL_RemoveSurfaceAlternateImages`]
    /// - [`SDL_SurfaceHasAlternateImages`]
    pub fn SDL_GetSurfaceImages(
        surface: *mut SDL_Surface,
        count: *mut ::core::ffi::c_int,
    ) -> *mut *mut SDL_Surface;
}

unsafe extern "C" {
    /// Remove all alternate versions of a surface.
    ///
    /// This function removes a reference from all the alternative versions,
    /// destroying them if this is the last reference to them.
    ///
    /// ## Parameters
    /// - `surface`: the [`SDL_Surface`] structure to update.
    ///
    /// ## Thread safety
    /// This function can be called on different threads with
    ///   different surfaces.
    ///
    /// ## Availability
    /// This function is available since SDL 3.2.0.
    ///
    /// ## See also
    /// - [`SDL_AddSurfaceAlternateImage`]
    /// - [`SDL_GetSurfaceImages`]
    /// - [`SDL_SurfaceHasAlternateImages`]
    pub fn SDL_RemoveSurfaceAlternateImages(surface: *mut SDL_Surface);
}

unsafe extern "C" {
    /// Set up a surface for directly accessing the pixels.
    ///
    /// Between calls to [`SDL_LockSurface()`] / [`SDL_UnlockSurface()`], you can write to
    /// and read from `surface->pixels`, using the pixel format stored in
    /// `surface->format`. Once you are done accessing the surface, you should use
    /// [`SDL_UnlockSurface()`] to release it.
    ///
    /// Not all surfaces require locking. If `SDL_MUSTLOCK(surface)` evaluates to
    /// 0, then you can read and write to the surface at any time, and the pixel
    /// format of the surface will not change.
    ///
    /// ## Parameters
    /// - `surface`: the [`SDL_Surface`] structure to be locked.
    ///
    /// ## Return value
    /// Returns true on success or false on failure; call [`SDL_GetError()`] for more
    ///   information.
    ///
    /// ## Thread safety
    /// This function can be called on different threads with
    ///   different surfaces. The locking referred to by this function
    ///   is making the pixels available for direct access, not
    ///   thread-safe locking.
    ///
    /// ## Availability
    /// This function is available since SDL 3.2.0.
    ///
    /// ## See also
    /// - [`SDL_MUSTLOCK`]
    /// - [`SDL_UnlockSurface`]
    pub fn SDL_LockSurface(surface: *mut SDL_Surface) -> ::core::primitive::bool;
}

unsafe extern "C" {
    /// Release a surface after directly accessing the pixels.
    ///
    /// ## Parameters
    /// - `surface`: the [`SDL_Surface`] structure to be unlocked.
    ///
    /// ## Thread safety
    /// This function is not thread safe. The locking referred to by
    ///   this function is making the pixels available for direct
    ///   access, not thread-safe locking.
    ///
    /// ## Availability
    /// This function is available since SDL 3.2.0.
    ///
    /// ## See also
    /// - [`SDL_LockSurface`]
    pub fn SDL_UnlockSurface(surface: *mut SDL_Surface);
}

unsafe extern "C" {
    /// Load a BMP, PNG or JPEG image from a seekable SDL data stream.
    ///
    /// This is designed as a convenience function for loading images from trusted
    /// sources. Crashes or other issues with invalid content should not be
    /// considered security issues. If you want to load arbitrary images you should
    /// use an image loading library designed with security in mind.
    ///
    /// The new surface should be freed with [`SDL_DestroySurface()`]. Not doing so
    /// will result in a memory leak.
    ///
    /// ## Parameters
    /// - `src`: the data stream for the surface.
    /// - `closeio`: if true, calls [`SDL_CloseIO()`] on `src` before returning, even
    ///   in the case of an error.
    ///
    /// ## Return value
    /// Returns a pointer to a new [`SDL_Surface`] structure or NULL on failure; call
    ///   [`SDL_GetError()`] for more information.
    ///
    /// ## Thread safety
    /// It is safe to call this function from any thread.
    ///
    /// ## Availability
    /// This function is available since SDL 3.4.0.
    ///
    /// ## See also
    /// - [`SDL_DestroySurface`]
    /// - [`SDL_LoadSurface`]
    pub fn SDL_LoadSurface_IO(
        src: *mut SDL_IOStream,
        closeio: ::core::primitive::bool,
    ) -> *mut SDL_Surface;
}

unsafe extern "C" {
    /// Load a BMP, PNG or JPEG image from a file.
    ///
    /// This is designed as a convenience function for loading images from trusted
    /// sources. Crashes or other issues with invalid content should not be
    /// considered security issues. If you want to load arbitrary images you should
    /// use an image loading library designed with security in mind.
    ///
    /// The new surface should be freed with [`SDL_DestroySurface()`]. Not doing so
    /// will result in a memory leak.
    ///
    /// ## Parameters
    /// - `file`: the file to load.
    ///
    /// ## Return value
    /// Returns a pointer to a new [`SDL_Surface`] structure or NULL on failure; call
    ///   [`SDL_GetError()`] for more information.
    ///
    /// ## Thread safety
    /// It is safe to call this function from any thread.
    ///
    /// ## Availability
    /// This function is available since SDL 3.4.0.
    ///
    /// ## See also
    /// - [`SDL_DestroySurface`]
    /// - [`SDL_LoadSurface_IO`]
    pub fn SDL_LoadSurface(file: *const ::core::ffi::c_char) -> *mut SDL_Surface;
}

unsafe extern "C" {
    /// Load a BMP image from a seekable SDL data stream.
    ///
    /// This is designed as a convenience function for loading images from trusted
    /// sources. Crashes or other issues with invalid content should not be
    /// considered security issues. If you want to load arbitrary images you should
    /// use an image loading library designed with security in mind.
    ///
    /// The new surface should be freed with [`SDL_DestroySurface()`]. Not doing so
    /// will result in a memory leak.
    ///
    /// ## Parameters
    /// - `src`: the data stream for the surface.
    /// - `closeio`: if true, calls [`SDL_CloseIO()`] on `src` before returning, even
    ///   in the case of an error.
    ///
    /// ## Return value
    /// Returns a pointer to a new [`SDL_Surface`] structure or NULL on failure; call
    ///   [`SDL_GetError()`] for more information.
    ///
    /// ## Thread safety
    /// It is safe to call this function from any thread.
    ///
    /// ## Availability
    /// This function is available since SDL 3.2.0.
    ///
    /// ## See also
    /// - [`SDL_DestroySurface`]
    /// - [`SDL_LoadBMP`]
    /// - [`SDL_SaveBMP_IO`]
    pub fn SDL_LoadBMP_IO(
        src: *mut SDL_IOStream,
        closeio: ::core::primitive::bool,
    ) -> *mut SDL_Surface;
}

unsafe extern "C" {
    /// Load a BMP image from a file.
    ///
    /// This is designed as a convenience function for loading images from trusted
    /// sources. Crashes or other issues with invalid content should not be
    /// considered security issues. If you want to load arbitrary images you should
    /// use an image loading library designed with security in mind.
    ///
    /// The new surface should be freed with [`SDL_DestroySurface()`]. Not doing so
    /// will result in a memory leak.
    ///
    /// ## Parameters
    /// - `file`: the BMP file to load.
    ///
    /// ## Return value
    /// Returns a pointer to a new [`SDL_Surface`] structure or NULL on failure; call
    ///   [`SDL_GetError()`] for more information.
    ///
    /// ## Thread safety
    /// It is safe to call this function from any thread.
    ///
    /// ## Availability
    /// This function is available since SDL 3.2.0.
    ///
    /// ## See also
    /// - [`SDL_DestroySurface`]
    /// - [`SDL_LoadBMP_IO`]
    /// - [`SDL_SaveBMP`]
    pub fn SDL_LoadBMP(file: *const ::core::ffi::c_char) -> *mut SDL_Surface;
}

unsafe extern "C" {
    /// Save a surface to a seekable SDL data stream in BMP format.
    ///
    /// Surfaces with a 24-bit, 32-bit and paletted format get saved in the BMP
    /// directly. Other RGB formats with 8-bit or higher get converted to a 24-bit
    /// surface or, if they have an alpha mask or a colorkey, to a 32-bit surface
    /// before they are saved. YUV and LSB paletted 1-bit and 4-bit formats are not
    /// supported.
    ///
    /// ## Parameters
    /// - `surface`: the [`SDL_Surface`] structure containing the image to be saved.
    /// - `dst`: a data stream to save to.
    /// - `closeio`: if true, calls [`SDL_CloseIO()`] on `dst` before returning, even
    ///   in the case of an error.
    ///
    /// ## Return value
    /// Returns true on success or false on failure; call [`SDL_GetError()`] for more
    ///   information.
    ///
    /// ## Thread safety
    /// This function can be called on different threads with
    ///   different surfaces.
    ///
    /// ## Availability
    /// This function is available since SDL 3.2.0.
    ///
    /// ## See also
    /// - [`SDL_LoadBMP_IO`]
    /// - [`SDL_SaveBMP`]
    pub fn SDL_SaveBMP_IO(
        surface: *mut SDL_Surface,
        dst: *mut SDL_IOStream,
        closeio: ::core::primitive::bool,
    ) -> ::core::primitive::bool;
}

unsafe extern "C" {
    /// Save a surface to a file in BMP format.
    ///
    /// Surfaces with a 24-bit, 32-bit, paletted formats get saved in the BMP
    /// directly. Other RGB formats with 8-bit or higher get converted to a 24-bit
    /// surface or, if they have an alpha mask or a colorkey, to a 32-bit surface
    /// before they are saved. YUV and LSB paletted 1-bit and 4-bit formats are not
    /// supported.
    ///
    /// ## Parameters
    /// - `surface`: the [`SDL_Surface`] structure containing the image to be saved.
    /// - `file`: a file to save to.
    ///
    /// ## Return value
    /// Returns true on success or false on failure; call [`SDL_GetError()`] for more
    ///   information.
    ///
    /// ## Thread safety
    /// This function can be called on different threads with
    ///   different surfaces.
    ///
    /// ## Availability
    /// This function is available since SDL 3.2.0.
    ///
    /// ## See also
    /// - [`SDL_LoadBMP`]
    /// - [`SDL_SaveBMP_IO`]
    pub fn SDL_SaveBMP(
        surface: *mut SDL_Surface,
        file: *const ::core::ffi::c_char,
    ) -> ::core::primitive::bool;
}

unsafe extern "C" {
    /// Load a PNG image from a seekable SDL data stream.
    ///
    /// This is designed as a convenience function for loading images from trusted
    /// sources. Crashes or other issues with invalid content should not be
    /// considered security issues. If you want to load arbitrary images you should
    /// use libpng or another image loading library designed with security in mind.
    ///
    /// The new surface should be freed with [`SDL_DestroySurface()`]. Not doing so
    /// will result in a memory leak.
    ///
    /// ## Parameters
    /// - `src`: the data stream for the surface.
    /// - `closeio`: if true, calls [`SDL_CloseIO()`] on `src` before returning, even
    ///   in the case of an error.
    ///
    /// ## Return value
    /// Returns a pointer to a new [`SDL_Surface`] structure or NULL on failure; call
    ///   [`SDL_GetError()`] for more information.
    ///
    /// ## Thread safety
    /// It is safe to call this function from any thread.
    ///
    /// ## Availability
    /// This function is available since SDL 3.4.0.
    ///
    /// ## See also
    /// - [`SDL_DestroySurface`]
    /// - [`SDL_LoadPNG`]
    /// - [`SDL_SavePNG_IO`]
    pub fn SDL_LoadPNG_IO(
        src: *mut SDL_IOStream,
        closeio: ::core::primitive::bool,
    ) -> *mut SDL_Surface;
}

unsafe extern "C" {
    /// Load a PNG image from a file.
    ///
    /// This is designed as a convenience function for loading images from trusted
    /// sources. Crashes or other issues with invalid content should not be
    /// considered security issues. If you want to load arbitrary images you should
    /// use libpng or another image loading library designed with security in mind.
    ///
    /// The new surface should be freed with [`SDL_DestroySurface()`]. Not doing so
    /// will result in a memory leak.
    ///
    /// ## Parameters
    /// - `file`: the PNG file to load.
    ///
    /// ## Return value
    /// Returns a pointer to a new [`SDL_Surface`] structure or NULL on failure; call
    ///   [`SDL_GetError()`] for more information.
    ///
    /// ## Thread safety
    /// It is safe to call this function from any thread.
    ///
    /// ## Availability
    /// This function is available since SDL 3.4.0.
    ///
    /// ## See also
    /// - [`SDL_DestroySurface`]
    /// - [`SDL_LoadPNG_IO`]
    /// - [`SDL_SavePNG`]
    pub fn SDL_LoadPNG(file: *const ::core::ffi::c_char) -> *mut SDL_Surface;
}

unsafe extern "C" {
    /// Save a surface to a seekable SDL data stream in PNG format.
    ///
    /// ## Parameters
    /// - `surface`: the [`SDL_Surface`] structure containing the image to be saved.
    /// - `dst`: a data stream to save to.
    /// - `closeio`: if true, calls [`SDL_CloseIO()`] on `dst` before returning, even
    ///   in the case of an error.
    ///
    /// ## Return value
    /// Returns true on success or false on failure; call [`SDL_GetError()`] for more
    ///   information.
    ///
    /// ## Thread safety
    /// This function can be called on different threads with
    ///   different surfaces.
    ///
    /// ## Availability
    /// This function is available since SDL 3.4.0.
    ///
    /// ## See also
    /// - [`SDL_LoadPNG_IO`]
    /// - [`SDL_SavePNG`]
    pub fn SDL_SavePNG_IO(
        surface: *mut SDL_Surface,
        dst: *mut SDL_IOStream,
        closeio: ::core::primitive::bool,
    ) -> ::core::primitive::bool;
}

unsafe extern "C" {
    /// Save a surface to a file in PNG format.
    ///
    /// ## Parameters
    /// - `surface`: the [`SDL_Surface`] structure containing the image to be saved.
    /// - `file`: a file to save to.
    ///
    /// ## Return value
    /// Returns true on success or false on failure; call [`SDL_GetError()`] for more
    ///   information.
    ///
    /// ## Thread safety
    /// This function can be called on different threads with
    ///   different surfaces.
    ///
    /// ## Availability
    /// This function is available since SDL 3.4.0.
    ///
    /// ## See also
    /// - [`SDL_LoadPNG`]
    /// - [`SDL_SavePNG_IO`]
    pub fn SDL_SavePNG(
        surface: *mut SDL_Surface,
        file: *const ::core::ffi::c_char,
    ) -> ::core::primitive::bool;
}

unsafe extern "C" {
    /// Load a JPEG image from a seekable SDL data stream.
    ///
    /// This is designed as a convenience function for loading images from trusted
    /// sources. Crashes or other issues with invalid content should not be
    /// considered security issues. If you want to load arbitrary images you should
    /// use libjpeg or another image loading library designed with security in
    /// mind.
    ///
    /// The new surface should be freed with [`SDL_DestroySurface()`]. Not doing so
    /// will result in a memory leak.
    ///
    /// ## Parameters
    /// - `src`: the data stream for the surface.
    /// - `closeio`: if true, calls [`SDL_CloseIO()`] on `src` before returning, even
    ///   in the case of an error.
    ///
    /// ## Return value
    /// Returns a pointer to a new [`SDL_Surface`] structure or NULL on failure; call
    ///   [`SDL_GetError()`] for more information.
    ///
    /// ## Thread safety
    /// It is safe to call this function from any thread.
    ///
    /// ## Availability
    /// This function is available since SDL 3.6.0.
    ///
    /// ## See also
    /// - [`SDL_DestroySurface`]
    /// - [`SDL_LoadJPG`]
    pub fn SDL_LoadJPG_IO(
        src: *mut SDL_IOStream,
        closeio: ::core::primitive::bool,
    ) -> *mut SDL_Surface;
}

unsafe extern "C" {
    /// Load a JPEG image from a file.
    ///
    /// This is designed as a convenience function for loading images from trusted
    /// sources. Crashes or other issues with invalid content should not be
    /// considered security issues. If you want to load arbitrary images you should
    /// use libjpeg or another image loading library designed with security in
    /// mind.
    ///
    /// The new surface should be freed with [`SDL_DestroySurface()`]. Not doing so
    /// will result in a memory leak.
    ///
    /// ## Parameters
    /// - `file`: the JPG file to load.
    ///
    /// ## Return value
    /// Returns a pointer to a new [`SDL_Surface`] structure or NULL on failure; call
    ///   [`SDL_GetError()`] for more information.
    ///
    /// ## Thread safety
    /// It is safe to call this function from any thread.
    ///
    /// ## Availability
    /// This function is available since SDL 3.6.0.
    ///
    /// ## See also
    /// - [`SDL_DestroySurface`]
    /// - [`SDL_LoadJPG_IO`]
    pub fn SDL_LoadJPG(file: *const ::core::ffi::c_char) -> *mut SDL_Surface;
}

unsafe extern "C" {
    /// Set the RLE acceleration hint for a surface.
    ///
    /// If RLE is enabled, color key and alpha blending blits are much faster, but
    /// the surface must be locked before directly accessing the pixels.
    ///
    /// ## Parameters
    /// - `surface`: the [`SDL_Surface`] structure to optimize.
    /// - `enabled`: true to enable RLE acceleration, false to disable it.
    ///
    /// ## Return value
    /// Returns true on success or false on failure; call [`SDL_GetError()`] for more
    ///   information.
    ///
    /// ## Thread safety
    /// This function can be called on different threads with
    ///   different surfaces.
    ///
    /// ## Availability
    /// This function is available since SDL 3.2.0.
    ///
    /// ## See also
    /// - [`SDL_BlitSurface`]
    /// - [`SDL_LockSurface`]
    /// - [`SDL_UnlockSurface`]
    pub fn SDL_SetSurfaceRLE(
        surface: *mut SDL_Surface,
        enabled: ::core::primitive::bool,
    ) -> ::core::primitive::bool;
}

unsafe extern "C" {
    /// Returns whether the surface is RLE enabled.
    ///
    /// It is safe to pass a NULL `surface` here; it will return false.
    ///
    /// ## Parameters
    /// - `surface`: the [`SDL_Surface`] structure to query.
    ///
    /// ## Return value
    /// Returns true if the surface is RLE enabled, false otherwise.
    ///
    /// ## Thread safety
    /// It is safe to call this function from any thread.
    ///
    /// ## Availability
    /// This function is available since SDL 3.2.0.
    ///
    /// ## See also
    /// - [`SDL_SetSurfaceRLE`]
    pub fn SDL_SurfaceHasRLE(surface: *mut SDL_Surface) -> ::core::primitive::bool;
}

unsafe extern "C" {
    /// Set the color key (transparent pixel) in a surface.
    ///
    /// The color key defines a pixel value that will be treated as transparent in
    /// a blit. For example, one can use this to specify that cyan pixels should be
    /// considered transparent, and therefore not rendered.
    ///
    /// It is a pixel of the format used by the surface, as generated by
    /// [`SDL_MapRGB()`].
    ///
    /// ## Parameters
    /// - `surface`: the [`SDL_Surface`] structure to update.
    /// - `enabled`: true to enable color key, false to disable color key.
    /// - `key`: the transparent pixel.
    ///
    /// ## Return value
    /// Returns true on success or false on failure; call [`SDL_GetError()`] for more
    ///   information.
    ///
    /// ## Thread safety
    /// This function can be called on different threads with
    ///   different surfaces.
    ///
    /// ## Availability
    /// This function is available since SDL 3.2.0.
    ///
    /// ## See also
    /// - [`SDL_GetSurfaceColorKey`]
    /// - [`SDL_SetSurfaceRLE`]
    /// - [`SDL_SurfaceHasColorKey`]
    pub fn SDL_SetSurfaceColorKey(
        surface: *mut SDL_Surface,
        enabled: ::core::primitive::bool,
        key: Uint32,
    ) -> ::core::primitive::bool;
}

unsafe extern "C" {
    /// Returns whether the surface has a color key.
    ///
    /// It is safe to pass a NULL `surface` here; it will return false.
    ///
    /// ## Parameters
    /// - `surface`: the [`SDL_Surface`] structure to query.
    ///
    /// ## Return value
    /// Returns true if the surface has a color key, false otherwise.
    ///
    /// ## Thread safety
    /// It is safe to call this function from any thread.
    ///
    /// ## Availability
    /// This function is available since SDL 3.2.0.
    ///
    /// ## See also
    /// - [`SDL_SetSurfaceColorKey`]
    /// - [`SDL_GetSurfaceColorKey`]
    pub fn SDL_SurfaceHasColorKey(surface: *mut SDL_Surface) -> ::core::primitive::bool;
}

unsafe extern "C" {
    /// Get the color key (transparent pixel) for a surface.
    ///
    /// The color key is a pixel of the format used by the surface, as generated by
    /// [`SDL_MapRGB()`].
    ///
    /// If the surface doesn't have color key enabled this function returns false.
    ///
    /// ## Parameters
    /// - `surface`: the [`SDL_Surface`] structure to query.
    /// - `key`: a pointer filled in with the transparent pixel.
    ///
    /// ## Return value
    /// Returns true on success or false on failure; call [`SDL_GetError()`] for more
    ///   information.
    ///
    /// ## Thread safety
    /// It is safe to call this function from any thread.
    ///
    /// ## Availability
    /// This function is available since SDL 3.2.0.
    ///
    /// ## See also
    /// - [`SDL_SetSurfaceColorKey`]
    /// - [`SDL_SurfaceHasColorKey`]
    pub fn SDL_GetSurfaceColorKey(
        surface: *mut SDL_Surface,
        key: *mut Uint32,
    ) -> ::core::primitive::bool;
}

unsafe extern "C" {
    /// Set an additional color value multiplied into blit operations.
    ///
    /// When this surface is blitted, during the blit operation each source color
    /// channel is modulated by the appropriate color value according to the
    /// following formula:
    ///
    /// `srcC = srcC * (color / 255)`
    ///
    /// ## Parameters
    /// - `surface`: the [`SDL_Surface`] structure to update.
    /// - `r`: the red color value multiplied into blit operations.
    /// - `g`: the green color value multiplied into blit operations.
    /// - `b`: the blue color value multiplied into blit operations.
    ///
    /// ## Return value
    /// Returns true on success or false on failure; call [`SDL_GetError()`] for more
    ///   information.
    ///
    /// ## Thread safety
    /// This function can be called on different threads with
    ///   different surfaces.
    ///
    /// ## Availability
    /// This function is available since SDL 3.2.0.
    ///
    /// ## See also
    /// - [`SDL_GetSurfaceColorMod`]
    /// - [`SDL_SetSurfaceAlphaMod`]
    pub fn SDL_SetSurfaceColorMod(
        surface: *mut SDL_Surface,
        r: Uint8,
        g: Uint8,
        b: Uint8,
    ) -> ::core::primitive::bool;
}

unsafe extern "C" {
    /// Get the additional color value multiplied into blit operations.
    ///
    /// ## Parameters
    /// - `surface`: the [`SDL_Surface`] structure to query.
    /// - `r`: a pointer filled in with the current red color value.
    /// - `g`: a pointer filled in with the current green color value.
    /// - `b`: a pointer filled in with the current blue color value.
    ///
    /// ## Return value
    /// Returns true on success or false on failure; call [`SDL_GetError()`] for more
    ///   information.
    ///
    /// ## Thread safety
    /// This function can be called on different threads with
    ///   different surfaces.
    ///
    /// ## Availability
    /// This function is available since SDL 3.2.0.
    ///
    /// ## See also
    /// - [`SDL_GetSurfaceAlphaMod`]
    /// - [`SDL_SetSurfaceColorMod`]
    pub fn SDL_GetSurfaceColorMod(
        surface: *mut SDL_Surface,
        r: *mut Uint8,
        g: *mut Uint8,
        b: *mut Uint8,
    ) -> ::core::primitive::bool;
}

unsafe extern "C" {
    /// Set an additional alpha value used in blit operations.
    ///
    /// When this surface is blitted, during the blit operation the source alpha
    /// value is modulated by this alpha value according to the following formula:
    ///
    /// `srcA = srcA * (alpha / 255)`
    ///
    /// ## Parameters
    /// - `surface`: the [`SDL_Surface`] structure to update.
    /// - `alpha`: the alpha value multiplied into blit operations.
    ///
    /// ## Return value
    /// Returns true on success or false on failure; call [`SDL_GetError()`] for more
    ///   information.
    ///
    /// ## Thread safety
    /// This function can be called on different threads with
    ///   different surfaces.
    ///
    /// ## Availability
    /// This function is available since SDL 3.2.0.
    ///
    /// ## See also
    /// - [`SDL_GetSurfaceAlphaMod`]
    /// - [`SDL_SetSurfaceColorMod`]
    pub fn SDL_SetSurfaceAlphaMod(
        surface: *mut SDL_Surface,
        alpha: Uint8,
    ) -> ::core::primitive::bool;
}

unsafe extern "C" {
    /// Get the additional alpha value used in blit operations.
    ///
    /// ## Parameters
    /// - `surface`: the [`SDL_Surface`] structure to query.
    /// - `alpha`: a pointer filled in with the current alpha value.
    ///
    /// ## Return value
    /// Returns true on success or false on failure; call [`SDL_GetError()`] for more
    ///   information.
    ///
    /// ## Thread safety
    /// It is safe to call this function from any thread.
    ///
    /// ## Availability
    /// This function is available since SDL 3.2.0.
    ///
    /// ## See also
    /// - [`SDL_GetSurfaceColorMod`]
    /// - [`SDL_SetSurfaceAlphaMod`]
    pub fn SDL_GetSurfaceAlphaMod(
        surface: *mut SDL_Surface,
        alpha: *mut Uint8,
    ) -> ::core::primitive::bool;
}

unsafe extern "C" {
    /// Set the blend mode used for blit operations.
    ///
    /// To copy a surface to another surface (or texture) without blending with the
    /// existing data, the blendmode of the SOURCE surface should be set to
    /// [`SDL_BLENDMODE_NONE`].
    ///
    /// ## Parameters
    /// - `surface`: the [`SDL_Surface`] structure to update.
    /// - `blendMode`: the [`SDL_BlendMode`] to use for blit blending.
    ///
    /// ## Return value
    /// Returns true on success or false on failure; call [`SDL_GetError()`] for more
    ///   information.
    ///
    /// ## Thread safety
    /// This function can be called on different threads with
    ///   different surfaces.
    ///
    /// ## Availability
    /// This function is available since SDL 3.2.0.
    ///
    /// ## See also
    /// - [`SDL_GetSurfaceBlendMode`]
    pub fn SDL_SetSurfaceBlendMode(
        surface: *mut SDL_Surface,
        blendMode: SDL_BlendMode,
    ) -> ::core::primitive::bool;
}

unsafe extern "C" {
    /// Get the blend mode used for blit operations.
    ///
    /// ## Parameters
    /// - `surface`: the [`SDL_Surface`] structure to query.
    /// - `blendMode`: a pointer filled in with the current [`SDL_BlendMode`].
    ///
    /// ## Return value
    /// Returns true on success or false on failure; call [`SDL_GetError()`] for more
    ///   information.
    ///
    /// ## Thread safety
    /// It is safe to call this function from any thread.
    ///
    /// ## Availability
    /// This function is available since SDL 3.2.0.
    ///
    /// ## See also
    /// - [`SDL_SetSurfaceBlendMode`]
    pub fn SDL_GetSurfaceBlendMode(
        surface: *mut SDL_Surface,
        blendMode: *mut SDL_BlendMode,
    ) -> ::core::primitive::bool;
}

unsafe extern "C" {
    /// Set the clipping rectangle for a surface.
    ///
    /// When `surface` is the destination of a blit, only the area within the clip
    /// rectangle is drawn into.
    ///
    /// Note that blits are automatically clipped to the edges of the source and
    /// destination surfaces.
    ///
    /// ## Parameters
    /// - `surface`: the [`SDL_Surface`] structure to be clipped.
    /// - `rect`: the [`SDL_Rect`] structure representing the clipping rectangle, or
    ///   NULL to disable clipping.
    ///
    /// ## Return value
    /// Returns true if the rectangle intersects the surface, otherwise false and
    ///   blits will be completely clipped.
    ///
    /// ## Thread safety
    /// This function can be called on different threads with
    ///   different surfaces.
    ///
    /// ## Availability
    /// This function is available since SDL 3.2.0.
    ///
    /// ## See also
    /// - [`SDL_GetSurfaceClipRect`]
    pub fn SDL_SetSurfaceClipRect(
        surface: *mut SDL_Surface,
        rect: *const SDL_Rect,
    ) -> ::core::primitive::bool;
}

unsafe extern "C" {
    /// Get the clipping rectangle for a surface.
    ///
    /// When `surface` is the destination of a blit, only the area within the clip
    /// rectangle is drawn into.
    ///
    /// ## Parameters
    /// - `surface`: the [`SDL_Surface`] structure representing the surface to be
    ///   clipped.
    /// - `rect`: an [`SDL_Rect`] structure filled in with the clipping rectangle for
    ///   the surface.
    ///
    /// ## Return value
    /// Returns true on success or false on failure; call [`SDL_GetError()`] for more
    ///   information.
    ///
    /// ## Thread safety
    /// This function can be called on different threads with
    ///   different surfaces.
    ///
    /// ## Availability
    /// This function is available since SDL 3.2.0.
    ///
    /// ## See also
    /// - [`SDL_SetSurfaceClipRect`]
    pub fn SDL_GetSurfaceClipRect(
        surface: *mut SDL_Surface,
        rect: *mut SDL_Rect,
    ) -> ::core::primitive::bool;
}

unsafe extern "C" {
    /// Flip a surface vertically or horizontally.
    ///
    /// ## Parameters
    /// - `surface`: the surface to flip.
    /// - `flip`: the direction to flip.
    ///
    /// ## Return value
    /// Returns true on success or false on failure; call [`SDL_GetError()`] for more
    ///   information.
    ///
    /// ## Thread safety
    /// This function can be called on different threads with
    ///   different surfaces.
    ///
    /// ## Availability
    /// This function is available since SDL 3.2.0.
    pub fn SDL_FlipSurface(
        surface: *mut SDL_Surface,
        flip: SDL_FlipMode,
    ) -> ::core::primitive::bool;
}

unsafe extern "C" {
    /// Return a copy of a surface rotated clockwise a number of degrees.
    ///
    /// The angle of rotation can be negative for counter-clockwise rotation.
    ///
    /// When the rotation isn't a multiple of 90 degrees, the resulting surface is
    /// larger than the original, with the background filled in with the colorkey,
    /// if available, or RGBA 255/255/255/0 if not.
    ///
    /// If `surface` has the [`SDL_PROP_SURFACE_ROTATION_FLOAT`] property set on it,
    /// the new copy will have the adjusted value set: if the rotation property is
    /// 90 and `angle` was 30, the new surface will have a property value of 60
    /// (that is: to be upright vs gravity, this surface needs to rotate 60 more
    /// degrees). However, note that further rotations on the new surface in this
    /// example will produce unexpected results, since the image will have resized
    /// and padded to accommodate the not-90 degree angle.
    ///
    /// ## Parameters
    /// - `surface`: the surface to rotate.
    /// - `angle`: the rotation angle, in degrees.
    ///
    /// ## Return value
    /// Returns a rotated copy of the surface or NULL on failure; call
    ///   [`SDL_GetError()`] for more information.
    ///
    /// ## Thread safety
    /// This function can be called on different threads with
    ///   different surfaces.
    ///
    /// ## Availability
    /// This function is available since SDL 3.4.0.
    pub fn SDL_RotateSurface(
        surface: *mut SDL_Surface,
        angle: ::core::ffi::c_float,
    ) -> *mut SDL_Surface;
}

unsafe extern "C" {
    /// Creates a new surface identical to the existing surface.
    ///
    /// If the original surface has alternate images, the new surface will have a
    /// reference to them as well.
    ///
    /// The returned surface should be freed with [`SDL_DestroySurface()`].
    ///
    /// ## Parameters
    /// - `surface`: the surface to duplicate.
    ///
    /// ## Return value
    /// Returns a copy of the surface or NULL on failure; call [`SDL_GetError()`] for
    ///   more information.
    ///
    /// ## Thread safety
    /// This function can be called on different threads with
    ///   different surfaces.
    ///
    /// ## Availability
    /// This function is available since SDL 3.2.0.
    ///
    /// ## See also
    /// - [`SDL_DestroySurface`]
    pub fn SDL_DuplicateSurface(surface: *mut SDL_Surface) -> *mut SDL_Surface;
}

unsafe extern "C" {
    /// Creates a new surface identical to the existing surface, scaled to the
    /// desired size.
    ///
    /// The returned surface should be freed with [`SDL_DestroySurface()`].
    ///
    /// ## Parameters
    /// - `surface`: the surface to duplicate and scale.
    /// - `width`: the width of the new surface.
    /// - `height`: the height of the new surface.
    /// - `scaleMode`: the [`SDL_ScaleMode`] to be used.
    ///
    /// ## Return value
    /// Returns a copy of the surface or NULL on failure; call [`SDL_GetError()`] for
    ///   more information.
    ///
    /// ## Thread safety
    /// This function can be called on different threads with
    ///   different surfaces.
    ///
    /// ## Availability
    /// This function is available since SDL 3.2.0.
    ///
    /// ## See also
    /// - [`SDL_DestroySurface`]
    pub fn SDL_ScaleSurface(
        surface: *mut SDL_Surface,
        width: ::core::ffi::c_int,
        height: ::core::ffi::c_int,
        scaleMode: SDL_ScaleMode,
    ) -> *mut SDL_Surface;
}

unsafe extern "C" {
    /// Copy an existing surface to a new surface of the specified format.
    ///
    /// This function is used to optimize images for faster *repeat* blitting. This
    /// is accomplished by converting the original and storing the result as a new
    /// surface. The new, optimized surface can then be used as the source for
    /// future blits, making them faster.
    ///
    /// If you are converting to an indexed surface and want to map colors to a
    /// palette, you can use [`SDL_ConvertSurfaceAndColorspace()`] instead.
    ///
    /// If the original surface has alternate images, the new surface will have a
    /// reference to them as well.
    ///
    /// ## Parameters
    /// - `surface`: the existing [`SDL_Surface`] structure to convert.
    /// - `format`: the new pixel format.
    ///
    /// ## Return value
    /// Returns the new [`SDL_Surface`] structure that is created or NULL on failure;
    ///   call [`SDL_GetError()`] for more information.
    ///
    /// ## Thread safety
    /// This function can be called on different threads with
    ///   different surfaces.
    ///
    /// ## Availability
    /// This function is available since SDL 3.2.0.
    ///
    /// ## See also
    /// - [`SDL_ConvertSurfaceAndColorspace`]
    /// - [`SDL_DestroySurface`]
    pub fn SDL_ConvertSurface(
        surface: *mut SDL_Surface,
        format: SDL_PixelFormat,
    ) -> *mut SDL_Surface;
}

unsafe extern "C" {
    /// Copy an existing surface to a new surface of the specified format and
    /// colorspace.
    ///
    /// This function converts an existing surface to a new format and colorspace
    /// and returns the new surface. This will perform any pixel format and
    /// colorspace conversion needed.
    ///
    /// If the original surface has alternate images, the new surface will have a
    /// reference to them as well.
    ///
    /// ## Parameters
    /// - `surface`: the existing [`SDL_Surface`] structure to convert.
    /// - `format`: the new pixel format.
    /// - `palette`: an optional palette to use for indexed formats, may be NULL.
    /// - `colorspace`: the new colorspace.
    /// - `props`: an [`SDL_PropertiesID`] with additional color properties, or 0.
    ///
    /// ## Return value
    /// Returns the new [`SDL_Surface`] structure that is created or NULL on failure;
    ///   call [`SDL_GetError()`] for more information.
    ///
    /// ## Thread safety
    /// This function can be called on different threads with
    ///   different surfaces.
    ///
    /// ## Availability
    /// This function is available since SDL 3.2.0.
    ///
    /// ## See also
    /// - [`SDL_ConvertSurface`]
    /// - [`SDL_DestroySurface`]
    pub fn SDL_ConvertSurfaceAndColorspace(
        surface: *mut SDL_Surface,
        format: SDL_PixelFormat,
        palette: *mut SDL_Palette,
        colorspace: SDL_Colorspace,
        props: SDL_PropertiesID,
    ) -> *mut SDL_Surface;
}

unsafe extern "C" {
    /// Copy a block of pixels of one format to another format.
    ///
    /// ## Parameters
    /// - `width`: the width of the block to copy, in pixels.
    /// - `height`: the height of the block to copy, in pixels.
    /// - `src_format`: an [`SDL_PixelFormat`] value of the `src` pixels format.
    /// - `src`: a pointer to the source pixels.
    /// - `src_pitch`: the pitch of the source pixels, in bytes.
    /// - `dst_format`: an [`SDL_PixelFormat`] value of the `dst` pixels format.
    /// - `dst`: a pointer to be filled in with new pixel data.
    /// - `dst_pitch`: the pitch of the destination pixels, in bytes.
    ///
    /// ## Return value
    /// Returns true on success or false on failure; call [`SDL_GetError()`] for more
    ///   information.
    ///
    /// ## Thread safety
    /// The same destination pixels should not be used from two
    ///   threads at once. It is safe to use the same source pixels
    ///   from multiple threads.
    ///
    /// ## Availability
    /// This function is available since SDL 3.2.0.
    ///
    /// ## See also
    /// - [`SDL_ConvertPixelsAndColorspace`]
    pub fn SDL_ConvertPixels(
        width: ::core::ffi::c_int,
        height: ::core::ffi::c_int,
        src_format: SDL_PixelFormat,
        src: *const ::core::ffi::c_void,
        src_pitch: ::core::ffi::c_int,
        dst_format: SDL_PixelFormat,
        dst: *mut ::core::ffi::c_void,
        dst_pitch: ::core::ffi::c_int,
    ) -> ::core::primitive::bool;
}

unsafe extern "C" {
    /// Copy a block of pixels of one format and colorspace to another format and
    /// colorspace.
    ///
    /// ## Parameters
    /// - `width`: the width of the block to copy, in pixels.
    /// - `height`: the height of the block to copy, in pixels.
    /// - `src_format`: an [`SDL_PixelFormat`] value of the `src` pixels format.
    /// - `src_colorspace`: an [`SDL_Colorspace`] value describing the colorspace of
    ///   the `src` pixels.
    /// - `src_properties`: an [`SDL_PropertiesID`] with additional source color
    ///   properties, or 0.
    /// - `src`: a pointer to the source pixels.
    /// - `src_pitch`: the pitch of the source pixels, in bytes.
    /// - `dst_format`: an [`SDL_PixelFormat`] value of the `dst` pixels format.
    /// - `dst_colorspace`: an [`SDL_Colorspace`] value describing the colorspace of
    ///   the `dst` pixels.
    /// - `dst_properties`: an [`SDL_PropertiesID`] with additional destination color
    ///   properties, or 0.
    /// - `dst`: a pointer to be filled in with new pixel data.
    /// - `dst_pitch`: the pitch of the destination pixels, in bytes.
    ///
    /// ## Return value
    /// Returns true on success or false on failure; call [`SDL_GetError()`] for more
    ///   information.
    ///
    /// ## Thread safety
    /// The same destination pixels should not be used from two
    ///   threads at once. It is safe to use the same source pixels
    ///   from multiple threads.
    ///
    /// ## Availability
    /// This function is available since SDL 3.2.0.
    ///
    /// ## See also
    /// - [`SDL_ConvertPixels`]
    pub fn SDL_ConvertPixelsAndColorspace(
        width: ::core::ffi::c_int,
        height: ::core::ffi::c_int,
        src_format: SDL_PixelFormat,
        src_colorspace: SDL_Colorspace,
        src_properties: SDL_PropertiesID,
        src: *const ::core::ffi::c_void,
        src_pitch: ::core::ffi::c_int,
        dst_format: SDL_PixelFormat,
        dst_colorspace: SDL_Colorspace,
        dst_properties: SDL_PropertiesID,
        dst: *mut ::core::ffi::c_void,
        dst_pitch: ::core::ffi::c_int,
    ) -> ::core::primitive::bool;
}

unsafe extern "C" {
    /// Premultiply the alpha on a block of pixels.
    ///
    /// This is safe to use with src == dst, but not for other overlapping areas.
    ///
    /// ## Parameters
    /// - `width`: the width of the block to convert, in pixels.
    /// - `height`: the height of the block to convert, in pixels.
    /// - `src_format`: an [`SDL_PixelFormat`] value of the `src` pixels format.
    /// - `src`: a pointer to the source pixels.
    /// - `src_pitch`: the pitch of the source pixels, in bytes.
    /// - `dst_format`: an [`SDL_PixelFormat`] value of the `dst` pixels format.
    /// - `dst`: a pointer to be filled in with premultiplied pixel data.
    /// - `dst_pitch`: the pitch of the destination pixels, in bytes.
    /// - `linear`: true to convert from sRGB to linear space for the alpha
    ///   multiplication, false to do multiplication in sRGB space.
    ///
    /// ## Return value
    /// Returns true on success or false on failure; call [`SDL_GetError()`] for more
    ///   information.
    ///
    /// ## Thread safety
    /// The same destination pixels should not be used from two
    ///   threads at once. It is safe to use the same source pixels
    ///   from multiple threads.
    ///
    /// ## Availability
    /// This function is available since SDL 3.2.0.
    pub fn SDL_PremultiplyAlpha(
        width: ::core::ffi::c_int,
        height: ::core::ffi::c_int,
        src_format: SDL_PixelFormat,
        src: *const ::core::ffi::c_void,
        src_pitch: ::core::ffi::c_int,
        dst_format: SDL_PixelFormat,
        dst: *mut ::core::ffi::c_void,
        dst_pitch: ::core::ffi::c_int,
        linear: ::core::primitive::bool,
    ) -> ::core::primitive::bool;
}

unsafe extern "C" {
    /// Premultiply the alpha in a surface.
    ///
    /// This is safe to use with src == dst, but not for other overlapping areas.
    ///
    /// ## Parameters
    /// - `surface`: the surface to modify.
    /// - `linear`: true to convert from sRGB to linear space for the alpha
    ///   multiplication, false to do multiplication in sRGB space.
    ///
    /// ## Return value
    /// Returns true on success or false on failure; call [`SDL_GetError()`] for more
    ///   information.
    ///
    /// ## Thread safety
    /// This function can be called on different threads with
    ///   different surfaces.
    ///
    /// ## Availability
    /// This function is available since SDL 3.2.0.
    pub fn SDL_PremultiplySurfaceAlpha(
        surface: *mut SDL_Surface,
        linear: ::core::primitive::bool,
    ) -> ::core::primitive::bool;
}

unsafe extern "C" {
    /// Clear a surface with a specific color, with floating point precision.
    ///
    /// This function handles all surface formats, and ignores any clip rectangle.
    ///
    /// If the surface is YUV, the color is assumed to be in the sRGB colorspace,
    /// otherwise the color is assumed to be in the colorspace of the surface.
    ///
    /// ## Parameters
    /// - `surface`: the [`SDL_Surface`] to clear.
    /// - `r`: the red component of the pixel, normally in the range 0-1.
    /// - `g`: the green component of the pixel, normally in the range 0-1.
    /// - `b`: the blue component of the pixel, normally in the range 0-1.
    /// - `a`: the alpha component of the pixel, normally in the range 0-1.
    ///
    /// ## Return value
    /// Returns true on success or false on failure; call [`SDL_GetError()`] for more
    ///   information.
    ///
    /// ## Thread safety
    /// This function can be called on different threads with
    ///   different surfaces.
    ///
    /// ## Availability
    /// This function is available since SDL 3.2.0.
    pub fn SDL_ClearSurface(
        surface: *mut SDL_Surface,
        r: ::core::ffi::c_float,
        g: ::core::ffi::c_float,
        b: ::core::ffi::c_float,
        a: ::core::ffi::c_float,
    ) -> ::core::primitive::bool;
}

unsafe extern "C" {
    /// Perform a fast fill of a rectangle with a specific color.
    ///
    /// `color` should be a pixel of the format used by the surface, and can be
    /// generated by [`SDL_MapRGB()`] or [`SDL_MapRGBA()`]. If the color value contains an
    /// alpha component then the destination is simply filled with that alpha
    /// information, no blending takes place.
    ///
    /// If there is a clip rectangle set on the destination (set via
    /// [`SDL_SetSurfaceClipRect()`]), then this function will fill based on the
    /// intersection of the clip rectangle and `rect`.
    ///
    /// ## Parameters
    /// - `dst`: the [`SDL_Surface`] structure that is the drawing target.
    /// - `rect`: the [`SDL_Rect`] structure representing the rectangle to fill, or
    ///   NULL to fill the entire surface.
    /// - `color`: the color to fill with.
    ///
    /// ## Return value
    /// Returns true on success or false on failure; call [`SDL_GetError()`] for more
    ///   information.
    ///
    /// ## Thread safety
    /// This function can be called on different threads with
    ///   different surfaces.
    ///
    /// ## Availability
    /// This function is available since SDL 3.2.0.
    ///
    /// ## See also
    /// - [`SDL_FillSurfaceRects`]
    pub fn SDL_FillSurfaceRect(
        dst: *mut SDL_Surface,
        rect: *const SDL_Rect,
        color: Uint32,
    ) -> ::core::primitive::bool;
}

unsafe extern "C" {
    /// Perform a fast fill of a set of rectangles with a specific color.
    ///
    /// `color` should be a pixel of the format used by the surface, and can be
    /// generated by [`SDL_MapRGB()`] or [`SDL_MapRGBA()`]. If the color value contains an
    /// alpha component then the destination is simply filled with that alpha
    /// information, no blending takes place.
    ///
    /// If there is a clip rectangle set on the destination (set via
    /// [`SDL_SetSurfaceClipRect()`]), then this function will fill based on the
    /// intersection of the clip rectangle and `rect`.
    ///
    /// ## Parameters
    /// - `dst`: the [`SDL_Surface`] structure that is the drawing target.
    /// - `rects`: an array of [`SDL_Rect`]s representing the rectangles to fill.
    /// - `count`: the number of rectangles in the array.
    /// - `color`: the color to fill with.
    ///
    /// ## Return value
    /// Returns true on success or false on failure; call [`SDL_GetError()`] for more
    ///   information.
    ///
    /// ## Thread safety
    /// This function can be called on different threads with
    ///   different surfaces.
    ///
    /// ## Availability
    /// This function is available since SDL 3.2.0.
    ///
    /// ## See also
    /// - [`SDL_FillSurfaceRect`]
    pub fn SDL_FillSurfaceRects(
        dst: *mut SDL_Surface,
        rects: *const SDL_Rect,
        count: ::core::ffi::c_int,
        color: Uint32,
    ) -> ::core::primitive::bool;
}

unsafe extern "C" {
    /// Performs a fast blit from the source surface to the destination surface
    /// with clipping.
    ///
    /// If either `srcrect` or `dstrect` are NULL, the entire surface (`src` or
    /// `dst`) is copied while ensuring clipping to `dst->clip_rect`.
    ///
    /// The blit function should not be called on a locked surface.
    ///
    /// The blit semantics for surfaces with and without blending and colorkey are
    /// defined as follows:
    ///
    /// ```text
    ///    RGBA->RGB:
    ///      Source surface blend mode set to SDL_BLENDMODE_BLEND:
    ///       alpha-blend (using the source alpha-channel and per-surface alpha)
    ///       SDL_SRCCOLORKEY ignored.
    ///     Source surface blend mode set to SDL_BLENDMODE_NONE:
    ///       copy RGB.
    ///       if SDL_SRCCOLORKEY set, only copy the pixels that do not match the
    ///       RGB values of the source color key, ignoring alpha in the
    ///       comparison.
    ///
    ///   RGB->RGBA:
    ///     Source surface blend mode set to SDL_BLENDMODE_BLEND:
    ///       alpha-blend (using the source per-surface alpha)
    ///     Source surface blend mode set to SDL_BLENDMODE_NONE:
    ///       copy RGB, set destination alpha to source per-surface alpha value.
    ///     both:
    ///       if SDL_SRCCOLORKEY set, only copy the pixels that do not match the
    ///       source color key.
    ///
    ///   RGBA->RGBA:
    ///     Source surface blend mode set to SDL_BLENDMODE_BLEND:
    ///       alpha-blend (using the source alpha-channel and per-surface alpha)
    ///       SDL_SRCCOLORKEY ignored.
    ///     Source surface blend mode set to SDL_BLENDMODE_NONE:
    ///       copy all of RGBA to the destination.
    ///       if SDL_SRCCOLORKEY set, only copy the pixels that do not match the
    ///       RGB values of the source color key, ignoring alpha in the
    ///       comparison.
    ///
    ///   RGB->RGB:
    ///     Source surface blend mode set to SDL_BLENDMODE_BLEND:
    ///       alpha-blend (using the source per-surface alpha)
    ///     Source surface blend mode set to SDL_BLENDMODE_NONE:
    ///       copy RGB.
    ///     both:
    ///       if SDL_SRCCOLORKEY set, only copy the pixels that do not match the
    ///       source color key.
    /// ```
    ///
    /// ## Parameters
    /// - `src`: the [`SDL_Surface`] structure to be copied from.
    /// - `srcrect`: the [`SDL_Rect`] structure representing the rectangle to be
    ///   copied, or NULL to copy the entire surface.
    /// - `dst`: the [`SDL_Surface`] structure that is the blit target.
    /// - `dstrect`: the [`SDL_Rect`] structure representing the x and y position in
    ///   the destination surface, or NULL for (0,0). The width and
    ///   height are ignored, and are copied from `srcrect`. If you
    ///   want a specific width and height, you should use
    ///   [`SDL_BlitSurfaceScaled()`].
    ///
    /// ## Return value
    /// Returns true on success or false on failure; call [`SDL_GetError()`] for more
    ///   information.
    ///
    /// ## Thread safety
    /// Only one thread should be using the `src` and `dst` surfaces
    ///   at any given time.
    ///
    /// ## Availability
    /// This function is available since SDL 3.2.0.
    ///
    /// ## See also
    /// - [`SDL_BlitSurfaceScaled`]
    pub fn SDL_BlitSurface(
        src: *mut SDL_Surface,
        srcrect: *const SDL_Rect,
        dst: *mut SDL_Surface,
        dstrect: *const SDL_Rect,
    ) -> ::core::primitive::bool;
}

unsafe extern "C" {
    /// Perform low-level surface blitting only.
    ///
    /// This is a semi-private blit function and it performs low-level surface
    /// blitting, assuming the input rectangles have already been clipped.
    ///
    /// ## Parameters
    /// - `src`: the [`SDL_Surface`] structure to be copied from.
    /// - `srcrect`: the [`SDL_Rect`] structure representing the rectangle to be
    ///   copied, may not be NULL.
    /// - `dst`: the [`SDL_Surface`] structure that is the blit target.
    /// - `dstrect`: the [`SDL_Rect`] structure representing the target rectangle in
    ///   the destination surface, may not be NULL.
    ///
    /// ## Return value
    /// Returns true on success or false on failure; call [`SDL_GetError()`] for more
    ///   information.
    ///
    /// ## Thread safety
    /// Only one thread should be using the `src` and `dst` surfaces
    ///   at any given time.
    ///
    /// ## Availability
    /// This function is available since SDL 3.2.0.
    ///
    /// ## See also
    /// - [`SDL_BlitSurface`]
    pub fn SDL_BlitSurfaceUnchecked(
        src: *mut SDL_Surface,
        srcrect: *const SDL_Rect,
        dst: *mut SDL_Surface,
        dstrect: *const SDL_Rect,
    ) -> ::core::primitive::bool;
}

unsafe extern "C" {
    /// Perform a scaled blit to a destination surface, which may be of a different
    /// format.
    ///
    /// ## Parameters
    /// - `src`: the [`SDL_Surface`] structure to be copied from.
    /// - `srcrect`: the [`SDL_Rect`] structure representing the rectangle to be
    ///   copied, or NULL to copy the entire surface.
    /// - `dst`: the [`SDL_Surface`] structure that is the blit target.
    /// - `dstrect`: the [`SDL_Rect`] structure representing the target rectangle in
    ///   the destination surface, or NULL to fill the entire
    ///   destination surface.
    /// - `scaleMode`: the [`SDL_ScaleMode`] to be used.
    ///
    /// ## Return value
    /// Returns true on success or false on failure; call [`SDL_GetError()`] for more
    ///   information.
    ///
    /// ## Thread safety
    /// Only one thread should be using the `src` and `dst` surfaces
    ///   at any given time.
    ///
    /// ## Availability
    /// This function is available since SDL 3.2.0.
    ///
    /// ## See also
    /// - [`SDL_BlitSurface`]
    pub fn SDL_BlitSurfaceScaled(
        src: *mut SDL_Surface,
        srcrect: *const SDL_Rect,
        dst: *mut SDL_Surface,
        dstrect: *const SDL_Rect,
        scaleMode: SDL_ScaleMode,
    ) -> ::core::primitive::bool;
}

unsafe extern "C" {
    /// Perform low-level surface scaled blitting only.
    ///
    /// This is a semi-private function and it performs low-level surface blitting,
    /// assuming the input rectangles have already been clipped.
    ///
    /// ## Parameters
    /// - `src`: the [`SDL_Surface`] structure to be copied from.
    /// - `srcrect`: the [`SDL_Rect`] structure representing the rectangle to be
    ///   copied, may not be NULL.
    /// - `dst`: the [`SDL_Surface`] structure that is the blit target.
    /// - `dstrect`: the [`SDL_Rect`] structure representing the target rectangle in
    ///   the destination surface, may not be NULL.
    /// - `scaleMode`: the [`SDL_ScaleMode`] to be used.
    ///
    /// ## Return value
    /// Returns true on success or false on failure; call [`SDL_GetError()`] for more
    ///   information.
    ///
    /// ## Thread safety
    /// Only one thread should be using the `src` and `dst` surfaces
    ///   at any given time.
    ///
    /// ## Availability
    /// This function is available since SDL 3.2.0.
    ///
    /// ## See also
    /// - [`SDL_BlitSurfaceScaled`]
    pub fn SDL_BlitSurfaceUncheckedScaled(
        src: *mut SDL_Surface,
        srcrect: *const SDL_Rect,
        dst: *mut SDL_Surface,
        dstrect: *const SDL_Rect,
        scaleMode: SDL_ScaleMode,
    ) -> ::core::primitive::bool;
}

unsafe extern "C" {
    /// Perform a stretched pixel copy from one surface to another.
    ///
    /// ## Parameters
    /// - `src`: the [`SDL_Surface`] structure to be copied from.
    /// - `srcrect`: the [`SDL_Rect`] structure representing the rectangle to be
    ///   copied, or NULL to copy the entire surface.
    /// - `dst`: the [`SDL_Surface`] structure that is the blit target.
    /// - `dstrect`: the [`SDL_Rect`] structure representing the target rectangle in
    ///   the destination surface, or NULL to fill the entire
    ///   destination surface.
    /// - `scaleMode`: the [`SDL_ScaleMode`] to be used.
    ///
    /// ## Return value
    /// Returns true on success or false on failure; call [`SDL_GetError()`] for more
    ///   information.
    ///
    /// ## Thread safety
    /// Only one thread should be using the `src` and `dst` surfaces
    ///   at any given time.
    ///
    /// ## Availability
    /// This function is available since SDL 3.4.0.
    ///
    /// ## See also
    /// - [`SDL_BlitSurfaceScaled`]
    pub fn SDL_StretchSurface(
        src: *mut SDL_Surface,
        srcrect: *const SDL_Rect,
        dst: *mut SDL_Surface,
        dstrect: *const SDL_Rect,
        scaleMode: SDL_ScaleMode,
    ) -> ::core::primitive::bool;
}

unsafe extern "C" {
    /// Perform a tiled blit to a destination surface, which may be of a different
    /// format.
    ///
    /// The pixels in `srcrect` will be repeated as many times as needed to
    /// completely fill `dstrect`.
    ///
    /// ## Parameters
    /// - `src`: the [`SDL_Surface`] structure to be copied from.
    /// - `srcrect`: the [`SDL_Rect`] structure representing the rectangle to be
    ///   copied, or NULL to copy the entire surface.
    /// - `dst`: the [`SDL_Surface`] structure that is the blit target.
    /// - `dstrect`: the [`SDL_Rect`] structure representing the target rectangle in
    ///   the destination surface, or NULL to fill the entire surface.
    ///
    /// ## Return value
    /// Returns true on success or false on failure; call [`SDL_GetError()`] for more
    ///   information.
    ///
    /// ## Thread safety
    /// Only one thread should be using the `src` and `dst` surfaces
    ///   at any given time.
    ///
    /// ## Availability
    /// This function is available since SDL 3.2.0.
    ///
    /// ## See also
    /// - [`SDL_BlitSurface`]
    pub fn SDL_BlitSurfaceTiled(
        src: *mut SDL_Surface,
        srcrect: *const SDL_Rect,
        dst: *mut SDL_Surface,
        dstrect: *const SDL_Rect,
    ) -> ::core::primitive::bool;
}

unsafe extern "C" {
    /// Perform a scaled and tiled blit to a destination surface, which may be of a
    /// different format.
    ///
    /// The pixels in `srcrect` will be scaled and repeated as many times as needed
    /// to completely fill `dstrect`.
    ///
    /// ## Parameters
    /// - `src`: the [`SDL_Surface`] structure to be copied from.
    /// - `srcrect`: the [`SDL_Rect`] structure representing the rectangle to be
    ///   copied, or NULL to copy the entire surface.
    /// - `scale`: the scale used to transform srcrect into the destination
    ///   rectangle, e.g. a 32x32 texture with a scale of 2 would fill
    ///   64x64 tiles.
    /// - `scaleMode`: scale algorithm to be used.
    /// - `dst`: the [`SDL_Surface`] structure that is the blit target.
    /// - `dstrect`: the [`SDL_Rect`] structure representing the target rectangle in
    ///   the destination surface, or NULL to fill the entire surface.
    ///
    /// ## Return value
    /// Returns true on success or false on failure; call [`SDL_GetError()`] for more
    ///   information.
    ///
    /// ## Thread safety
    /// Only one thread should be using the `src` and `dst` surfaces
    ///   at any given time.
    ///
    /// ## Availability
    /// This function is available since SDL 3.2.0.
    ///
    /// ## See also
    /// - [`SDL_BlitSurface`]
    pub fn SDL_BlitSurfaceTiledWithScale(
        src: *mut SDL_Surface,
        srcrect: *const SDL_Rect,
        scale: ::core::ffi::c_float,
        scaleMode: SDL_ScaleMode,
        dst: *mut SDL_Surface,
        dstrect: *const SDL_Rect,
    ) -> ::core::primitive::bool;
}

unsafe extern "C" {
    /// Perform a scaled blit using the 9-grid algorithm to a destination surface,
    /// which may be of a different format.
    ///
    /// The pixels in the source surface are split into a 3x3 grid, using the
    /// different corner sizes for each corner, and the sides and center making up
    /// the remaining pixels. The corners are then scaled using `scale` and fit
    /// into the corners of the destination rectangle. The sides and center are
    /// then stretched into place to cover the remaining destination rectangle.
    ///
    /// ## Parameters
    /// - `src`: the [`SDL_Surface`] structure to be copied from.
    /// - `srcrect`: the [`SDL_Rect`] structure representing the rectangle to be used
    ///   for the 9-grid, or NULL to use the entire surface.
    /// - `left_width`: the width, in pixels, of the left corners in `srcrect`.
    /// - `right_width`: the width, in pixels, of the right corners in `srcrect`.
    /// - `top_height`: the height, in pixels, of the top corners in `srcrect`.
    /// - `bottom_height`: the height, in pixels, of the bottom corners in
    ///   `srcrect`.
    /// - `scale`: the scale used to transform the corner of `srcrect` into the
    ///   corner of `dstrect`, or 0.0f for an unscaled blit.
    /// - `scaleMode`: scale algorithm to be used.
    /// - `dst`: the [`SDL_Surface`] structure that is the blit target.
    /// - `dstrect`: the [`SDL_Rect`] structure representing the target rectangle in
    ///   the destination surface, or NULL to fill the entire surface.
    ///
    /// ## Return value
    /// Returns true on success or false on failure; call [`SDL_GetError()`] for more
    ///   information.
    ///
    /// ## Thread safety
    /// Only one thread should be using the `src` and `dst` surfaces
    ///   at any given time.
    ///
    /// ## Availability
    /// This function is available since SDL 3.2.0.
    ///
    /// ## See also
    /// - [`SDL_BlitSurface`]
    pub fn SDL_BlitSurface9Grid(
        src: *mut SDL_Surface,
        srcrect: *const SDL_Rect,
        left_width: ::core::ffi::c_int,
        right_width: ::core::ffi::c_int,
        top_height: ::core::ffi::c_int,
        bottom_height: ::core::ffi::c_int,
        scale: ::core::ffi::c_float,
        scaleMode: SDL_ScaleMode,
        dst: *mut SDL_Surface,
        dstrect: *const SDL_Rect,
    ) -> ::core::primitive::bool;
}

unsafe extern "C" {
    /// Map an RGB triple to an opaque pixel value for a surface.
    ///
    /// This function maps the RGB color value to the specified pixel format and
    /// returns the pixel value best approximating the given RGB color value for
    /// the given pixel format.
    ///
    /// If the surface has a palette, the index of the closest matching color in
    /// the palette will be returned.
    ///
    /// If the surface pixel format has an alpha component it will be returned as
    /// all 1 bits (fully opaque).
    ///
    /// If the pixel format bpp (color depth) is less than 32-bpp then the unused
    /// upper bits of the return value can safely be ignored (e.g., with a 16-bpp
    /// format the return value can be assigned to a Uint16, and similarly a Uint8
    /// for an 8-bpp format).
    ///
    /// ## Parameters
    /// - `surface`: the surface to use for the pixel format and palette.
    /// - `r`: the red component of the pixel in the range 0-255.
    /// - `g`: the green component of the pixel in the range 0-255.
    /// - `b`: the blue component of the pixel in the range 0-255.
    ///
    /// ## Return value
    /// Returns a pixel value.
    ///
    /// ## Thread safety
    /// This function can be called on different threads with
    ///   different surfaces.
    ///
    /// ## Availability
    /// This function is available since SDL 3.2.0.
    ///
    /// ## See also
    /// - [`SDL_MapSurfaceRGBA`]
    pub fn SDL_MapSurfaceRGB(surface: *mut SDL_Surface, r: Uint8, g: Uint8, b: Uint8) -> Uint32;
}

unsafe extern "C" {
    /// Map an RGBA quadruple to a pixel value for a surface.
    ///
    /// This function maps the RGBA color value to the specified pixel format and
    /// returns the pixel value best approximating the given RGBA color value for
    /// the given pixel format.
    ///
    /// If the surface pixel format has no alpha component the alpha value will be
    /// ignored (as it will be in formats with a palette).
    ///
    /// If the surface has a palette, the index of the closest matching color in
    /// the palette will be returned.
    ///
    /// If the pixel format bpp (color depth) is less than 32-bpp then the unused
    /// upper bits of the return value can safely be ignored (e.g., with a 16-bpp
    /// format the return value can be assigned to a Uint16, and similarly a Uint8
    /// for an 8-bpp format).
    ///
    /// ## Parameters
    /// - `surface`: the surface to use for the pixel format and palette.
    /// - `r`: the red component of the pixel in the range 0-255.
    /// - `g`: the green component of the pixel in the range 0-255.
    /// - `b`: the blue component of the pixel in the range 0-255.
    /// - `a`: the alpha component of the pixel in the range 0-255.
    ///
    /// ## Return value
    /// Returns a pixel value.
    ///
    /// ## Thread safety
    /// This function can be called on different threads with
    ///   different surfaces.
    ///
    /// ## Availability
    /// This function is available since SDL 3.2.0.
    ///
    /// ## See also
    /// - [`SDL_MapSurfaceRGB`]
    pub fn SDL_MapSurfaceRGBA(
        surface: *mut SDL_Surface,
        r: Uint8,
        g: Uint8,
        b: Uint8,
        a: Uint8,
    ) -> Uint32;
}

unsafe extern "C" {
    /// Retrieves a single pixel from a surface as RGBA in the sRGB colorspace.
    ///
    /// This function prioritizes correctness over speed: it is suitable for unit
    /// tests, but is not intended for use in a game engine.
    ///
    /// Like [`SDL_GetRGBA`], this uses the entire 0..255 range when converting color
    /// components from pixel formats with less than 8 bits per RGB component.
    ///
    /// ## Parameters
    /// - `surface`: the surface to read.
    /// - `x`: the horizontal coordinate, 0 <= x < width.
    /// - `y`: the vertical coordinate, 0 <= y < height.
    /// - `r`: a pointer filled in with the red channel, 0-255, or NULL to ignore
    ///   this channel.
    /// - `g`: a pointer filled in with the green channel, 0-255, or NULL to
    ///   ignore this channel.
    /// - `b`: a pointer filled in with the blue channel, 0-255, or NULL to
    ///   ignore this channel.
    /// - `a`: a pointer filled in with the alpha channel, 0-255, or NULL to
    ///   ignore this channel.
    ///
    /// ## Return value
    /// Returns true on success or false on failure; call [`SDL_GetError()`] for more
    ///   information.
    ///
    /// ## Thread safety
    /// This function can be called on different threads with
    ///   different surfaces.
    ///
    /// ## Availability
    /// This function is available since SDL 3.2.0.
    pub fn SDL_ReadSurfacePixel(
        surface: *mut SDL_Surface,
        x: ::core::ffi::c_int,
        y: ::core::ffi::c_int,
        r: *mut Uint8,
        g: *mut Uint8,
        b: *mut Uint8,
        a: *mut Uint8,
    ) -> ::core::primitive::bool;
}

unsafe extern "C" {
    /// Retrieves a single pixel from a surface as RGBA in the sRGB colorspace.
    ///
    /// This function prioritizes correctness over speed: it is suitable for unit
    /// tests, but is not intended for use in a game engine.
    ///
    /// ## Parameters
    /// - `surface`: the surface to read.
    /// - `x`: the horizontal coordinate, 0 <= x < width.
    /// - `y`: the vertical coordinate, 0 <= y < height.
    /// - `r`: a pointer filled in with the red channel, normally in the range
    ///   0-1, or NULL to ignore this channel.
    /// - `g`: a pointer filled in with the green channel, normally in the range
    ///   0-1, or NULL to ignore this channel.
    /// - `b`: a pointer filled in with the blue channel, normally in the range
    ///   0-1, or NULL to ignore this channel.
    /// - `a`: a pointer filled in with the alpha channel, normally in the range
    ///   0-1, or NULL to ignore this channel.
    ///
    /// ## Return value
    /// Returns true on success or false on failure; call [`SDL_GetError()`] for more
    ///   information.
    ///
    /// ## Thread safety
    /// This function can be called on different threads with
    ///   different surfaces.
    ///
    /// ## Availability
    /// This function is available since SDL 3.2.0.
    pub fn SDL_ReadSurfacePixelFloat(
        surface: *mut SDL_Surface,
        x: ::core::ffi::c_int,
        y: ::core::ffi::c_int,
        r: *mut ::core::ffi::c_float,
        g: *mut ::core::ffi::c_float,
        b: *mut ::core::ffi::c_float,
        a: *mut ::core::ffi::c_float,
    ) -> ::core::primitive::bool;
}

unsafe extern "C" {
    /// Writes a single pixel to a surface.
    ///
    /// This function prioritizes correctness over speed: it is suitable for unit
    /// tests, but is not intended for use in a game engine.
    ///
    /// Like [`SDL_MapRGBA`], this uses the entire 0..255 range when converting color
    /// components from pixel formats with less than 8 bits per RGB component.
    ///
    /// ## Parameters
    /// - `surface`: the surface to write.
    /// - `x`: the horizontal coordinate, 0 <= x < width.
    /// - `y`: the vertical coordinate, 0 <= y < height.
    /// - `r`: the red channel value, 0-255.
    /// - `g`: the green channel value, 0-255.
    /// - `b`: the blue channel value, 0-255.
    /// - `a`: the alpha channel value, 0-255.
    ///
    /// ## Return value
    /// Returns true on success or false on failure; call [`SDL_GetError()`] for more
    ///   information.
    ///
    /// ## Thread safety
    /// This function can be called on different threads with
    ///   different surfaces.
    ///
    /// ## Availability
    /// This function is available since SDL 3.2.0.
    pub fn SDL_WriteSurfacePixel(
        surface: *mut SDL_Surface,
        x: ::core::ffi::c_int,
        y: ::core::ffi::c_int,
        r: Uint8,
        g: Uint8,
        b: Uint8,
        a: Uint8,
    ) -> ::core::primitive::bool;
}

unsafe extern "C" {
    /// Writes a single pixel to a surface.
    ///
    /// This function prioritizes correctness over speed: it is suitable for unit
    /// tests, but is not intended for use in a game engine.
    ///
    /// ## Parameters
    /// - `surface`: the surface to write.
    /// - `x`: the horizontal coordinate, 0 <= x < width.
    /// - `y`: the vertical coordinate, 0 <= y < height.
    /// - `r`: the red channel value, normally in the range 0-1.
    /// - `g`: the green channel value, normally in the range 0-1.
    /// - `b`: the blue channel value, normally in the range 0-1.
    /// - `a`: the alpha channel value, normally in the range 0-1.
    ///
    /// ## Return value
    /// Returns true on success or false on failure; call [`SDL_GetError()`] for more
    ///   information.
    ///
    /// ## Thread safety
    /// This function can be called on different threads with
    ///   different surfaces.
    ///
    /// ## Availability
    /// This function is available since SDL 3.2.0.
    pub fn SDL_WriteSurfacePixelFloat(
        surface: *mut SDL_Surface,
        x: ::core::ffi::c_int,
        y: ::core::ffi::c_int,
        r: ::core::ffi::c_float,
        g: ::core::ffi::c_float,
        b: ::core::ffi::c_float,
        a: ::core::ffi::c_float,
    ) -> ::core::primitive::bool;
}

#[cfg(doc)]
use crate::everything::*;
