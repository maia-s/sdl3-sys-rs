# Changes

- 0.8.0-pre-0:
    - Update sdl3-sys to 0.8.0-pre-0
    - MSRV 1.99

- 0.7.0
    - Update sdl3-sys to 0.7.0
    - Don't try to print the SDL error if main returns failure. The SDL error may no
      longer be available at that point. (Thanks to lyorig)

- 0.6.4:
    - Support renamed or relocated sdl3_main crate when calling attribute macros.
      Pass `sdl3_main = ::path::to::sdl3_main` as an argument to the macro, e.g.
      `#[::path::to::sdl3_main::app_impl(sdl3_main = ::path::to::sdl3_main)]`

- 0.6.3:
    - Implement `IntoAppResult` for `bool` and `Option<bool>` so that these can be
      returned from `app_iterate` and `app_event`. For `bool`, `true` translates to
      `Continue` and `false` translates to `Success`. For `Option<bool>`, `Some`
      translates as for bool, and `None` translates to `Failure`.

- 0.6.2:
    - Fix using `app_*` macros with app states that have generic arguments
      (all generics have to be known)

- 0.6.1:
    - Make `MainThreadToken::init()` safe
    - Fix undefined reference to `main_with_result` when using the `main` macro in
      some cases

- 0.6.0:
    - Update sdl3-sys to 0.6.0
    - `MainThreadToken::init()` is no longer necessary in most cases
    - Pass arguments to main on `std` (`!std` already did)
    - Add `MainThreadData::assert_new/get/get_mut`
    - Log error when converting to `AppResult*`
    - MSRV 1.85

- 0.5.4:
    - Fix accidental dependency on Rust 1.84

- 0.5.3:
    - Only use the alloc-less optimization of `run_async_on_main_thread` if the size of
      the callback is zero, because that's the only way to guarantee we won't copy
      uninit bytes, which would be unsound

- 0.5.2:
    - Fix more unsoundness in `run_async_on_main_thread`

- 0.5.1:
    - Fix unsoundness in `run_async_on_main_thread`
    - Don't allocate in `run_async_on_main_thread` unless it's necessary

- 0.5.0:
    - Update sdl3-sys to 0.5.0
    - Add optional parking_lot integration
    - Add `run_{sync,async}_on_main_thread` and `MainThreadData::get[_mut]_on_main_thread`
    - impl `Copy` for `MainThreadToken`
    - impl `FromResidual` for `AppResult*` on nightly

- 0.4.1:
    - Fix potential crash if `app_quit` takes no arguments and appstate is null

- 0.4.0:
    - Update sdl3-sys to 0.4.0 (first stable SDL 3 release)

- 0.3.0:
    - Update sdl3-sys to 0.3.0

- 0.2.0:
    - Update sdl3-sys to 0.2.0
    - Add `app_impl` attribute macro
    - Parser improvements

- 0.1.0:
    - First release
