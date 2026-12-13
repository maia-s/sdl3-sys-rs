//! CPU feature detection for SDL.
//!
//! These functions are largely concerned with reporting if the system has
//! access to various SIMD instruction sets, but also has other important info
//! to share, such as system RAM size and number of logical CPU cores.
//!
//! CPU instruction set checks, like [`SDL_HasSSE()`] and [`SDL_HasNEON()`], are
//! available on all platforms, even if they don't make sense (an ARM processor
//! will never have SSE and an x86 processor will never have NEON, for example,
//! but these functions still exist and will simply return false in these
//! cases).

use super::stdinc::*;

/// A guess for the cacheline size used for padding.
///
/// Most x86 processors have a 64 byte cache line. The 64-bit PowerPC
/// processors have a 128 byte cache line. We use the larger value to be
/// generally safe.
///
/// ## Availability
/// This macro is available since SDL 3.2.0.
pub const SDL_CACHELINE_SIZE: ::core::primitive::i32 = 128;

unsafe extern "C" {
    /// Get the number of logical CPU cores available.
    ///
    /// ## Return value
    /// Returns the total number of logical CPU cores. On CPUs that include
    ///   technologies such as hyperthreading, the number of logical cores
    ///   may be more than the number of physical cores.
    ///
    /// ## Thread safety
    /// It is safe to call this function from any thread.
    ///
    /// ## Availability
    /// This function is available since SDL 3.2.0.
    pub fn SDL_GetNumLogicalCPUCores() -> ::core::ffi::c_int;
}

unsafe extern "C" {
    /// Determine the L1 cache line size of the CPU.
    ///
    /// This is useful for determining multi-threaded structure padding or SIMD
    /// prefetch sizes.
    ///
    /// ## Return value
    /// Returns the L1 cache line size of the CPU, in bytes.
    ///
    /// ## Thread safety
    /// It is safe to call this function from any thread.
    ///
    /// ## Availability
    /// This function is available since SDL 3.2.0.
    pub fn SDL_GetCPUCacheLineSize() -> ::core::ffi::c_int;
}

unsafe extern "C" {
    /// Determine whether the CPU has AltiVec features.
    ///
    /// This always returns false on CPUs that aren't using PowerPC instruction
    /// sets.
    ///
    /// ## Return value
    /// Returns true if the CPU has AltiVec features or false if not.
    ///
    /// ## Thread safety
    /// It is safe to call this function from any thread.
    ///
    /// ## Availability
    /// This function is available since SDL 3.2.0.
    pub fn SDL_HasAltiVec() -> ::core::primitive::bool;
}

unsafe extern "C" {
    /// Determine whether the CPU has MMX features.
    ///
    /// This always returns false on CPUs that aren't using Intel instruction sets.
    ///
    /// ## Return value
    /// Returns true if the CPU has MMX features or false if not.
    ///
    /// ## Thread safety
    /// It is safe to call this function from any thread.
    ///
    /// ## Availability
    /// This function is available since SDL 3.2.0.
    pub fn SDL_HasMMX() -> ::core::primitive::bool;
}

unsafe extern "C" {
    /// Determine whether the CPU has SSE features.
    ///
    /// This always returns false on CPUs that aren't using Intel instruction sets.
    ///
    /// ## Return value
    /// Returns true if the CPU has SSE features or false if not.
    ///
    /// ## Thread safety
    /// It is safe to call this function from any thread.
    ///
    /// ## Availability
    /// This function is available since SDL 3.2.0.
    ///
    /// ## See also
    /// - [`SDL_HasSSE2`]
    /// - [`SDL_HasSSE3`]
    /// - [`SDL_HasSSE41`]
    /// - [`SDL_HasSSE42`]
    pub fn SDL_HasSSE() -> ::core::primitive::bool;
}

unsafe extern "C" {
    /// Determine whether the CPU has SSE2 features.
    ///
    /// This always returns false on CPUs that aren't using Intel instruction sets.
    ///
    /// ## Return value
    /// Returns true if the CPU has SSE2 features or false if not.
    ///
    /// ## Thread safety
    /// It is safe to call this function from any thread.
    ///
    /// ## Availability
    /// This function is available since SDL 3.2.0.
    ///
    /// ## See also
    /// - [`SDL_HasSSE`]
    /// - [`SDL_HasSSE3`]
    /// - [`SDL_HasSSE41`]
    /// - [`SDL_HasSSE42`]
    pub fn SDL_HasSSE2() -> ::core::primitive::bool;
}

unsafe extern "C" {
    /// Determine whether the CPU has SSE3 features.
    ///
    /// This always returns false on CPUs that aren't using Intel instruction sets.
    ///
    /// ## Return value
    /// Returns true if the CPU has SSE3 features or false if not.
    ///
    /// ## Thread safety
    /// It is safe to call this function from any thread.
    ///
    /// ## Availability
    /// This function is available since SDL 3.2.0.
    ///
    /// ## See also
    /// - [`SDL_HasSSE`]
    /// - [`SDL_HasSSE2`]
    /// - [`SDL_HasSSE41`]
    /// - [`SDL_HasSSE42`]
    pub fn SDL_HasSSE3() -> ::core::primitive::bool;
}

unsafe extern "C" {
    /// Determine whether the CPU has SSE4.1 features.
    ///
    /// This always returns false on CPUs that aren't using Intel instruction sets.
    ///
    /// ## Return value
    /// Returns true if the CPU has SSE4.1 features or false if not.
    ///
    /// ## Thread safety
    /// It is safe to call this function from any thread.
    ///
    /// ## Availability
    /// This function is available since SDL 3.2.0.
    ///
    /// ## See also
    /// - [`SDL_HasSSE`]
    /// - [`SDL_HasSSE2`]
    /// - [`SDL_HasSSE3`]
    /// - [`SDL_HasSSE42`]
    pub fn SDL_HasSSE41() -> ::core::primitive::bool;
}

unsafe extern "C" {
    /// Determine whether the CPU has SSE4.2 features.
    ///
    /// This always returns false on CPUs that aren't using Intel instruction sets.
    ///
    /// ## Return value
    /// Returns true if the CPU has SSE4.2 features or false if not.
    ///
    /// ## Thread safety
    /// It is safe to call this function from any thread.
    ///
    /// ## Availability
    /// This function is available since SDL 3.2.0.
    ///
    /// ## See also
    /// - [`SDL_HasSSE`]
    /// - [`SDL_HasSSE2`]
    /// - [`SDL_HasSSE3`]
    /// - [`SDL_HasSSE41`]
    pub fn SDL_HasSSE42() -> ::core::primitive::bool;
}

unsafe extern "C" {
    /// Determine whether the CPU has AVX features.
    ///
    /// This always returns false on CPUs that aren't using Intel instruction sets.
    ///
    /// ## Return value
    /// Returns true if the CPU has AVX features or false if not.
    ///
    /// ## Thread safety
    /// It is safe to call this function from any thread.
    ///
    /// ## Availability
    /// This function is available since SDL 3.2.0.
    ///
    /// ## See also
    /// - [`SDL_HasAVX2`]
    /// - [`SDL_HasAVX512F`]
    pub fn SDL_HasAVX() -> ::core::primitive::bool;
}

unsafe extern "C" {
    /// Determine whether the CPU has AVX2 features.
    ///
    /// This always returns false on CPUs that aren't using Intel instruction sets.
    ///
    /// ## Return value
    /// Returns true if the CPU has AVX2 features or false if not.
    ///
    /// ## Thread safety
    /// It is safe to call this function from any thread.
    ///
    /// ## Availability
    /// This function is available since SDL 3.2.0.
    ///
    /// ## See also
    /// - [`SDL_HasAVX`]
    /// - [`SDL_HasAVX512F`]
    pub fn SDL_HasAVX2() -> ::core::primitive::bool;
}

unsafe extern "C" {
    /// Determine whether the CPU has AVX-512F (foundation) features.
    ///
    /// This always returns false on CPUs that aren't using Intel instruction sets.
    ///
    /// ## Return value
    /// Returns true if the CPU has AVX-512F features or false if not.
    ///
    /// ## Thread safety
    /// It is safe to call this function from any thread.
    ///
    /// ## Availability
    /// This function is available since SDL 3.2.0.
    ///
    /// ## See also
    /// - [`SDL_HasAVX`]
    /// - [`SDL_HasAVX2`]
    pub fn SDL_HasAVX512F() -> ::core::primitive::bool;
}

unsafe extern "C" {
    /// Determine whether the CPU has ARM SIMD (ARMv6) features.
    ///
    /// This is different from ARM NEON, which is a different instruction set.
    ///
    /// This always returns false on CPUs that aren't using ARM instruction sets.
    ///
    /// ## Return value
    /// Returns true if the CPU has ARM SIMD features or false if not.
    ///
    /// ## Thread safety
    /// It is safe to call this function from any thread.
    ///
    /// ## Availability
    /// This function is available since SDL 3.2.0.
    ///
    /// ## See also
    /// - [`SDL_HasNEON`]
    pub fn SDL_HasARMSIMD() -> ::core::primitive::bool;
}

unsafe extern "C" {
    /// Determine whether the CPU has NEON (ARM SIMD) features.
    ///
    /// This always returns false on CPUs that aren't using ARM instruction sets.
    ///
    /// ## Return value
    /// Returns true if the CPU has ARM NEON features or false if not.
    ///
    /// ## Thread safety
    /// It is safe to call this function from any thread.
    ///
    /// ## Availability
    /// This function is available since SDL 3.2.0.
    pub fn SDL_HasNEON() -> ::core::primitive::bool;
}

unsafe extern "C" {
    /// Determine whether the CPU has SVE2 (Scalable Vector Extension 2).
    ///
    /// This is only relevant on ARM64 Linux. On other platforms it always returns
    /// false.
    ///
    /// ## Return value
    /// Returns true if the CPU has SVE2, false otherwise.
    ///
    /// ## Availability
    /// This function is available since SDL 3.6.0.
    pub fn SDL_HasSVE2() -> ::core::primitive::bool;
}

unsafe extern "C" {
    /// Determine whether the CPU has LSX (LOONGARCH SIMD) features.
    ///
    /// This always returns false on CPUs that aren't using LOONGARCH instruction
    /// sets.
    ///
    /// ## Return value
    /// Returns true if the CPU has LOONGARCH LSX features or false if not.
    ///
    /// ## Thread safety
    /// It is safe to call this function from any thread.
    ///
    /// ## Availability
    /// This function is available since SDL 3.2.0.
    pub fn SDL_HasLSX() -> ::core::primitive::bool;
}

unsafe extern "C" {
    /// Determine whether the CPU has LASX (LOONGARCH SIMD) features.
    ///
    /// This always returns false on CPUs that aren't using LOONGARCH instruction
    /// sets.
    ///
    /// ## Return value
    /// Returns true if the CPU has LOONGARCH LASX features or false if not.
    ///
    /// ## Thread safety
    /// It is safe to call this function from any thread.
    ///
    /// ## Availability
    /// This function is available since SDL 3.2.0.
    pub fn SDL_HasLASX() -> ::core::primitive::bool;
}

unsafe extern "C" {
    /// Get the amount of RAM configured in the system.
    ///
    /// ## Return value
    /// Returns the amount of RAM configured in the system in MiB.
    ///
    /// ## Thread safety
    /// It is safe to call this function from any thread.
    ///
    /// ## Availability
    /// This function is available since SDL 3.2.0.
    pub fn SDL_GetSystemRAM() -> ::core::ffi::c_int;
}

unsafe extern "C" {
    /// Report the alignment this system needs for SIMD allocations.
    ///
    /// This will return the minimum number of bytes to which a pointer must be
    /// aligned to be compatible with SIMD instructions on the current machine. For
    /// example, if the machine supports SSE only, it will return 16, but if it
    /// supports AVX-512F, it'll return 64 (etc). This only reports values for
    /// instruction sets SDL knows about, so if your SDL build doesn't have
    /// [`SDL_HasAVX512F()`], then it might return 16 for the SSE support it sees and
    /// not 64 for the AVX-512 instructions that exist but SDL doesn't know about.
    /// Plan accordingly.
    ///
    /// ## Return value
    /// Returns the alignment in bytes needed for available, known SIMD
    ///   instructions.
    ///
    /// ## Thread safety
    /// It is safe to call this function from any thread.
    ///
    /// ## Availability
    /// This function is available since SDL 3.2.0.
    ///
    /// ## See also
    /// - [`SDL_aligned_alloc`]
    /// - [`SDL_aligned_free`]
    pub fn SDL_GetSIMDAlignment() -> ::core::primitive::usize;
}

unsafe extern "C" {
    /// Report the size of a page of memory.
    ///
    /// Different platforms might have different memory page sizes. In current
    /// times, 4 kilobytes is not unusual, but newer systems are moving to larger
    /// page sizes, and esoteric platforms might have any unexpected size.
    ///
    /// Note that this function can return 0, which means SDL can't determine the
    /// page size on this platform. It will _not_ set an error string to be
    /// retrieved with [`SDL_GetError()`] in this case! In this case, defaulting to
    /// 4096 is often a reasonable option.
    ///
    /// ## Return value
    /// Returns the size of a single page of memory, in bytes, or 0 if SDL can't
    ///   determine this information.
    ///
    /// ## Thread safety
    /// It is safe to call this function from any thread.
    ///
    /// ## Availability
    /// This function is available since SDL 3.4.0.
    pub fn SDL_GetSystemPageSize() -> ::core::ffi::c_int;
}

#[cfg(doc)]
use crate::everything::*;
