use super::{
    Cfg, DefineState, Emit, EmitContext, EmitErr, EmitResult, Eval, StructSym, SymKind, Value,
};
use crate::parse::{
    Block, CanCmp, CanDefault, Define, DefineValue, DocComment, Expr, ExprNoCommaOrType, FnCall,
    Function, GetSpan, Ident, IdentOrKw, Item, Items, Kw_static, ParseErr, RustCode, Span,
    StringLiteral, StructOrUnion, Type, TypeDef, TypeDefKind, TypeEnum,
};
use core::fmt::Write;
use std::ffi::CString;
use str_block::str_block;

const OPENXR_SYS_CRATE_VERSIONS: &[(&str, &[&str])] = &[]; // not supported until SDL 3.6
const VULKAN_CRATE_VERSIONS: &[(&str, &[&str])] = &[("ash", &["0.38"])];
const WINDOWS_CRATE_VERSIONS: &[(&str, &[&str])] = &[("windows-sys", &["0.59"])];
const X11_CRATE_VERSIONS: &[(&str, &[&str])] = &[("x11", &["2"]), ("x11-dl", &["2"])];

fn integrate(
    ctx: &mut EmitContext,
    crates: &[(&str, &[&str])],
    f: impl Fn(&mut EmitContext, &str) -> EmitResult,
    f_else: impl FnOnce(&mut EmitContext) -> EmitResult,
) -> EmitResult {
    let mut not_cfg = Cfg::none();
    for (krate, ver_it) in crates {
        for ver in ver_it.iter() {
            let (vmaj, vmin) = ver.split_once('.').unwrap_or((ver, ""));
            let mut feature = format!("use-{krate}-v{vmaj}");
            let mut krate = format!("{krate}_v{vmaj}").replace('-', "_");
            if !vmin.is_empty() {
                feature = format!("{feature}-{vmin}");
                krate = format!("{krate}_{vmin}");
            }
            let feature = Cfg::one(feature);
            write!(ctx, "apply_cfg!(")?;
            ctx.emit_feature_cfg(&not_cfg.clone().not().all(feature.clone()))?;
            writeln!(ctx, " => {{")?;
            ctx.increase_indent();
            f(ctx, &krate)?;
            ctx.decrease_indent();
            writeln!(ctx, "}});")?;
            writeln!(ctx)?;
            not_cfg = not_cfg.any(feature);
        }
    }
    write!(ctx, "apply_cfg!(")?;
    if !ctx.emit_feature_cfg(&not_cfg.not())? {
        writeln!(ctx, "#[cfg(all())]")?;
    }
    writeln!(ctx, " => {{")?;
    ctx.increase_indent();
    f_else(ctx)?;
    ctx.decrease_indent();
    writeln!(ctx, "}});")?;
    writeln!(ctx)?;
    Ok(())
}

pub fn patch_emit_function(ctx: &mut EmitContext, f: &Function) -> Result<bool, EmitErr> {
    if let Some(_guard) = ctx.disable_patch_guard_if_patch_enabled() {
        let module = ctx.module().to_owned();
        return match (module.as_str(), f.ident.as_str()) {
            (_, "__debugbreak" | "_ReadWriteBarrier") => Ok(true), // skip emit
            ("atomic", "SDL_MemoryBarrierAcquireFunction" | "SDL_MemoryBarrierReleaseFunction") => {
                let ident = f.ident.as_str().strip_suffix("Function").unwrap();
                let ordering = ident.strip_prefix("SDL_MemoryBarrier").unwrap();
                writeln!(
                    ctx,
                    str_block! {r#"
                        #[inline(always)]
                        pub fn {}() {{
                            ::core::sync::atomic::fence(::core::sync::atomic::Ordering::{})
                        }}

                    "#},
                    ident, ordering
                )?;
                Ok(false)
            }
            ("bits", "SDL_MostSignificantBitIndex32") => {
                f.doc.emit(ctx)?;
                writeln!(ctx, "#[inline(always)]")?;
                writeln!(
                    ctx,
                    "pub const fn {}(x: Uint32) -> ::core::ffi::c_int {{",
                    f.ident
                )?;
                ctx.increase_indent();
                writeln!(ctx, "31 - (x.leading_zeros() as ::core::ffi::c_int)")?;
                ctx.decrease_indent();
                writeln!(ctx, "}}")?;
                writeln!(ctx)?;
                Ok(true)
            }
            ("stdinc", "SDL_abs") => {
                let mut fr = f.clone();
                let arg0 = &f.args.args[0];
                fr.extern_kw = None;
                fr.static_kw = Some(Kw_static { span: Span::none() });
                fr.body = Some(Block {
                    span: Span::none(),
                    items: Items(vec![Item::Expr(Expr::Value(Value::RustCode(
                        RustCode::boxed(
                            format!(
                                "return {arg0}.unsigned_abs() as _;",
                                arg0 = arg0.ident.as_ref().unwrap().as_str(),
                            ),
                            arg0.ty.clone(),
                            true,
                            false,
                        ),
                    )))]),
                });
                fr.emit(ctx)?;
                Ok(true)
            }
            ("stdinc", "SDL_copysign" | "SDL_copysignf") => {
                let mut fr = f.clone();
                let arg0 = &f.args.args[0];
                let arg1 = &f.args.args[1];
                fr.extern_kw = None;
                fr.static_kw = Some(Kw_static { span: Span::none() });
                fr.body = Some(Block {
                    span: Span::none(),
                    items: Items(vec![Item::Expr(Expr::Value(Value::RustCode(
                        RustCode::boxed(
                            format!(
                                "return {arg0}.copysign({arg1});",
                                arg0 = arg0.ident.as_ref().unwrap().as_str(),
                                arg1 = arg1.ident.as_ref().unwrap().as_str(),
                            ),
                            arg0.ty.clone(),
                            true,
                            false,
                        ),
                    )))]),
                });
                fr.emit(ctx)?;
                Ok(true)
            }
            ("stdinc", "SDL_fabs" | "SDL_fabsf") => {
                let mut fr = f.clone();
                let arg0 = &f.args.args[0];
                fr.extern_kw = None;
                fr.static_kw = Some(Kw_static { span: Span::none() });
                fr.body = Some(Block {
                    span: Span::none(),
                    items: Items(vec![Item::Expr(Expr::Value(Value::RustCode(
                        RustCode::boxed(
                            format!(
                                "return {arg0}.abs();",
                                arg0 = arg0.ident.as_ref().unwrap().as_str(),
                            ),
                            arg0.ty.clone(),
                            true,
                            false,
                        ),
                    )))]),
                });
                fr.emit(ctx)?;
                Ok(true)
            }
            ("stdinc", "SDL_isinf" | "SDL_isinff") => {
                let mut fr = f.clone();
                let arg0 = &f.args.args[0];
                fr.extern_kw = None;
                fr.static_kw = Some(Kw_static { span: Span::none() });
                fr.body = Some(Block {
                    span: Span::none(),
                    items: Items(vec![Item::Expr(Expr::Value(Value::RustCode(
                        RustCode::boxed(
                            format!(
                                "return {arg0}.is_infinite() as _;",
                                arg0 = arg0.ident.as_ref().unwrap().as_str(),
                            ),
                            arg0.ty.clone(),
                            true,
                            false,
                        ),
                    )))]),
                });
                fr.emit(ctx)?;
                Ok(true)
            }
            ("stdinc", "SDL_isnan" | "SDL_isnanf") => {
                let mut fr = f.clone();
                let arg0 = &f.args.args[0];
                fr.extern_kw = None;
                fr.static_kw = Some(Kw_static { span: Span::none() });
                fr.body = Some(Block {
                    span: Span::none(),
                    items: Items(vec![Item::Expr(Expr::Value(Value::RustCode(
                        RustCode::boxed(
                            format!(
                                "return {arg0}.is_nan() as _;",
                                arg0 = arg0.ident.as_ref().unwrap().as_str(),
                            ),
                            arg0.ty.clone(),
                            true,
                            false,
                        ),
                    )))]),
                });
                fr.emit(ctx)?;
                Ok(true)
            }
            ("stdinc", "SDL_memcpy" | "SDL_memmove") => {
                let mut f = f.clone();
                f.extern_kw = None;
                f.static_kw = Some(Kw_static { span: Span::none() });
                f.body = Some(Block {
                    span: Span::none(),
                    items: Items(vec![Item::Expr(Expr::Value(Value::RustCode(
                        RustCode::boxed(
                            format!(
                                "unsafe {{ ::core::ptr::{}(src.cast::<Uint8>(), dst.cast::<Uint8>(), len) }}; return dst",
                                if f.ident.as_str() == "SDL_memcpy" {
                                    "copy_nonoverlapping"
                                } else {
                                    "copy"
                                }
                            ),
                            Type::pointer(Type::void(), true),
                            true,
                            true,
                        ),
                    )))]),
                });
                f.emit(ctx)?;
                Ok(true)
            }
            ("vulkan", "SDL_Vulkan_GetVkGetInstanceProcAddr") => {
                let mut f = f.clone();
                f.doc.as_mut().unwrap().add_note(str_block! {"
                        As of `sdl3-sys` 0.6, the return type is correct for known targets, so you don't have
                        to cast it before use. It's compatible with the `ash` crate if you enable an integration
                        feature for that, but note that the type alias this function returns is an Option.
                    "});
                f.return_type = Type::ident_str("VkGetInstanceProcAddr");
                f.emit(ctx)?;

                writeln!(
                    ctx,
                    str_block! {r#"
                            /// (`sdl3-sys`) The definition of the `VkInstance` argument type can change based on enabled features. See [`VkInstance`].
                            pub type VkGetInstanceProcAddr = Option<unsafe extern "system" fn(VkInstance, *const ::core::ffi::c_char) -> VkVoidFunction>;

                            /// (`sdl3-sys`) Generic Vulkan void function. Cast to the appropriate type before use.
                            pub type VkVoidFunction = Option<unsafe extern "system" fn()>;
                        "#}
                )?;

                Ok(true)
            }
            _ => Ok(false),
        };
    }
    Ok(false)
}

pub fn patch_emit_define(ctx: &mut EmitContext, define: &Define) -> Result<bool, EmitErr> {
    if let Some(_guard) = ctx.disable_patch_guard_if_patch_enabled() {
        let module = ctx.module().to_owned();
        return match (module.as_str(), define.ident.as_str()) {
            (
                _,
                "main"
                | "SDL_arraysize"
                | "SDL_BeginThreadFunction"
                | "SDL_COMPILE_TIME_ASSERT"
                | "SDL_const_cast"
                | "SDL_EndThreadFunction"
                | "SDL_FILE"
                | "SDL_FUNCTION"
                | "SDL_HAS_BUILTIN"
                | "SDL_HAS_EXTENSION"
                | "SDL_IN_BYTECAP"
                | "SDL_INOUT_Z_CAP"
                | "SDL_LINE"
                | "SDL_MAIN_USE_CALLBACKS"
                | "SDL_memcpy"
                | "SDL_memmove"
                | "SDL_MemoryBarrierAcquire" // emitted in function patch for SDL_MemoryBarrier*Function
                | "SDL_MemoryBarrierRelease" // emitted in function patch for SDL_MemoryBarrier*Function
                | "SDL_memset"
                | "SDL_NULL_WHILE_LOOP_CONDITION"
                | "SDL_OUT_BYTECAP"
                | "SDL_OUT_CAP"
                | "SDL_OUT_Z_BYTECAP"
                | "SDL_OUT_Z_CAP"
                | "SDL_PRINTF_FORMAT_STRING"
                | "SDL_PRINTF_VARARG_FUNC"
                | "SDL_PRINTF_VARARG_FUNCV"
                | "SDL_reinterpret_cast"
                | "SDL_SCANF_FORMAT_STRING"
                | "SDL_SCANF_VARARG_FUNC"
                | "SDL_SCANF_VARARG_FUNCV"
                | "SDL_SINT64_C"
                | "SDL_stack_alloc"
                | "SDL_stack_free"
                | "SDL_static_cast"
                | "SDL_STRINGIFY_ARG"
                | "SDL_UINT64_C"
                | "SDL_zero"
                | "SDL_zeroa"
                | "VK_DEFINE_HANDLE"
                | "VK_DEFINE_NON_DISPATCHABLE_HANDLE"
                | "WGPU_OBJECT_ATTRIBUTE") => Ok(true),
            ("assert", "SDL_assert" | "SDL_assert_always" | "SDL_assert_paranoid" | "SDL_assert_release") => {
                let ident = define.ident.as_str();
                let func = if let DefineValue::Expr(Expr::FnCall(call)) = &define.value {
                    let Expr::Ident(func) = &*call.func else {
                        unreachable!()
                    };
                    func.as_str()
                } else {
                    // doc example
                    "SDL_disabled_assert"
                };

                define.doc.emit(ctx)?;
                writeln!(
                    ctx,
                    str_block! {r#"
                        #[doc(hidden)]
                        #[macro_export]
                        macro_rules! {} {{
                            ($condition:expr) => {{ $crate::assert::{}!($condition) }};
                        }}
                        #[doc(inline)]
                        pub use {};
                    "#},
                    ident, func, ident
                )?;
                Ok(true)
            }
            ("assert", "SDL_ASSERT_LEVEL") => {
                if let Ok(Some(_)) = define.value.try_eval(ctx) {
                    // skip non-doc
                    // (actual SDL_ASSERT_LEVEL is emitted in the patch for SDL_disabled_assert)
                } else {
                    // doc
                    let mut define = define.clone();
                    define.value = DefineValue::one();
                    define.emit(ctx)?;
                }
                Ok(true)
            }
            ("assert", "SDL_AssertBreakpoint") => {
                ctx.register_sym(
                    Ident::new_inline("SDL_AssertBreakpoint"),
                    None,
                    Some(Type::function(Vec::new(), Type::void(), true, true)),
                    None,
                    SymKind::Other,
                    false,
                    false,
                    CanCmp::No,
                    CanDefault::No,
                )?;
                define.doc.emit(ctx)?;
                ctx.write_str(str_block! {r#"
                    #[inline(always)]
                    pub unsafe fn SDL_AssertBreakpoint() {
                        unsafe { SDL_TriggerBreakpoint() }
                    }

                "#})?;
                Ok(true)
            }
            ("assert", "SDL_TriggerBreakpoint") => {
                ctx.register_sym(
                    Ident::new_inline("SDL_TriggerBreakpoint"),
                    None,
                    Some(Type::function(Vec::new(), Type::void(), true, true)),
                    None,
                    SymKind::Other,
                    false,
                    false,
                    CanCmp::No,
                    CanDefault::No,
                )?;
                define.doc.emit(ctx)?;
                ctx.write_str(str_block! {r#"
                    #[inline(always)]
                    pub unsafe fn SDL_TriggerBreakpoint() {
                        crate::breakpoint()
                    }

                "#})?;
                Ok(true)
            }
            ("assert", "SDL_disabled_assert") => {
                // emit SDL_ASSERT_LEVEL here to avoid extra target dependent config
                // (don't register the sym)
                ctx.write_str(str_block! {r#"
                    #[cfg(all(not(doc), feature = "assert-level-disabled"))]
                    pub const SDL_ASSERT_LEVEL: ::core::primitive::i32 = 0;
                    #[cfg(all(not(any(doc, feature = "assert-level-disabled")), feature = "assert-level-release"))]
                    pub const SDL_ASSERT_LEVEL: ::core::primitive::i32 = 1;
                    #[cfg(all(not(any(doc, feature = "assert-level-disabled", feature = "assert-level-release")), feature = "assert-level-debug"))]
                    pub const SDL_ASSERT_LEVEL: ::core::primitive::i32 = 2;
                    #[cfg(all(not(any(doc, feature = "assert-level-disabled", feature = "assert-level-release", feature = "assert-level-debug")), feature = "assert-level-paranoid"))]
                    pub const SDL_ASSERT_LEVEL: ::core::primitive::i32 = 3;

                "#})?;

                // emit SDL_disabled_assert
                define.doc.emit(ctx)?;
                ctx.write_str(str_block! {r#"
                    #[doc(hidden)]
                    #[macro_export]
                    macro_rules! SDL_disabled_assert {
                        ($condition:expr) => {{
                            if false {
                                let _ = $condition;
                            }
                        }};
                    }
                    #[doc(inline)]
                    pub use SDL_disabled_assert;

                "#})?;
                Ok(true)
            }
            ("assert", "SDL_enabled_assert") => {
                define.doc.emit(ctx)?;
                ctx.write_str(str_block! {r#"
                    #[doc(hidden)]
                    #[macro_export]
                    macro_rules! SDL_enabled_assert {
                        ($condition:expr) => {{
                            while !$condition {
                                // Yes, this is wildly unsafe, but it's fine! :thisisfine:
                                // - SDL uses a mutex to protect access to SDL_AssertData
                                // - The static mut can only be accessed through the pointer that's passed to SDL
                                let assert_data = {
                                    $crate::__const_c_str!(CONDITION = ::core::stringify!($condition));
                                    static mut SDL_ASSERT_DATA: $crate::assert::SDL_AssertData = $crate::assert::SDL_AssertData {
                                        always_ignore: false,
                                        trigger_count: 0,
                                        condition: CONDITION.as_ptr(),
                                        filename: ::core::ptr::null(),
                                        linenum: 0,
                                        function: ::core::ptr::null(),
                                        next: ::core::ptr::null(),
                                    };
                                    &raw mut SDL_ASSERT_DATA
                                };
                                const LOCATION: &::core::panic::Location = ::core::panic::Location::caller();
                                $crate::__const_c_str!(FILENAME = LOCATION.file());
                                match unsafe {
                                    $crate::assert::SDL_ReportAssertion(
                                        assert_data,
                                        b"???\0".as_ptr().cast::<::core::ffi::c_char>(),
                                        FILENAME.as_ptr(),
                                        LOCATION.line() as ::core::ffi::c_int,
                                    )
                                } {
                                    $crate::assert::SDL_ASSERTION_RETRY => continue,
                                    $crate::assert::SDL_ASSERTION_BREAK => unsafe { $crate::assert::SDL_AssertBreakpoint() },
                                    _ => (),
                                }
                                break
                            }
                        }};
                    }
                    #[doc(inline)]
                    pub use SDL_enabled_assert;

                "#})?;
                Ok(true)
            }
            ("atomic", "SDL_CompilerBarrier") => {
                define.doc.emit(ctx)?;
                ctx.write_str(str_block! {r#"
                    #[inline(always)]
                    pub fn SDL_CompilerBarrier() {
                        ::core::sync::atomic::compiler_fence(::core::sync::atomic::Ordering::SeqCst)
                    }

                "#})?;
                Ok(true)
            }
            ("atomic", "SDL_CPUPauseInstruction") => {
                define.doc.emit(ctx)?;
                // TODO: add more archs
                ctx.write_str(str_block! {r#"
                    #[inline(always)]
                    pub fn SDL_CPUPauseInstruction() {
                        ::core::hint::spin_loop();
                    }

                "#})?;
                Ok(true)
            }
            ("openxr", "PFN_xrGetInstanceProcAddr") => {
                define.doc.emit(ctx)?;
                writeln!(ctx, "pub type PFN_xrGetInstanceProcAddr = Option<unsafe extern \"system\" fn(XrInstance, *const ::core::ffi::c_char, *mut Option<unsafe extern \"system\" fn()>)>;")?;
                writeln!(ctx)?;
                Ok(true)
            }
            ("stdinc", "SDL_clamp") => {
                writeln!(ctx, "#[inline(always)]")?;
                writeln!(
                    ctx,
                    "pub fn SDL_clamp<T: Copy + PartialOrd>(x: T, a: T, b: T) -> T {{"
                )?;
                ctx.increase_indent();
                writeln!(ctx, "if x < a {{ a }} else if x > b {{ b }} else {{ x }}",)?;
                ctx.decrease_indent();
                writeln!(ctx, "}}")?;
                writeln!(ctx)?;
                Ok(true)
            }
            ("stdinc", "SDL_copyp") => {
                define.doc.emit(ctx)?;
                writeln!(ctx, "///")?;
                writeln!(ctx, "/// # Safety")?;
                writeln!(
                    ctx,
                    "/// It must be valid to write the memory pointed to by `src` to the memory pointed to by `dst`,"
                )?;
                writeln!(
                    ctx,
                    "/// and the memory pointed to by `src` and `dst` must not overlap"
                )?;
                writeln!(ctx, "#[inline(always)]")?;
                writeln!(
                    ctx,
                    "pub unsafe fn SDL_copyp<Dst: Sized, Src: Sized>(dst: *mut Dst, src: *const Src) -> *mut Dst {{"
                )?;
                ctx.increase_indent();
                writeln!(
                    ctx,
                    "const {{ assert!(::core::mem::size_of::<Dst>() == ::core::mem::size_of::<Src>()) }}"
                )?;
                writeln!(
                    ctx,
                    "unsafe {{ ::core::ptr::copy_nonoverlapping(src.cast::<Uint8>(), dst.cast::<Uint8>(), ::core::mem::size_of::<Src>()) }};"
                )?;
                writeln!(ctx, "dst")?;
                ctx.decrease_indent();
                writeln!(ctx, "}}")?;
                writeln!(ctx)?;
                Ok(true)
            }
            ("stdinc", "SDL_INIT_INTERFACE") => {
                define.doc.emit(ctx)?;
                writeln!(ctx, "///")?;
                writeln!(ctx, "/// ## Safety (`sdl3-sys`)")?;
                writeln!(
                    ctx,
                    "/// - `iface` must point to memory that is valid for writing the type `T`."
                )?;
                writeln!(ctx, "/// - The type `T` must be a `repr(C)` struct.")?;
                writeln!(
                    ctx,
                    "/// - The first field of the struct must be of type `u32`. It will be set to"
                )?;
                writeln!(ctx, "///   the size of the struct in bytes.")?;
                writeln!(
                    ctx,
                    "/// - The rest of the struct will be initialized as all zero bytes."
                )?;

                writeln!(ctx, "#[inline(always)]")?;
                writeln!(ctx, "pub unsafe fn SDL_INIT_INTERFACE<T>(iface: *mut T) {{")?;
                ctx.increase_indent();
                writeln!(
                    ctx,
                    "const {{ ::core::assert!(::core::mem::size_of::<T>() <= ::core::primitive::u32::MAX as usize) }};"
                )?;
                writeln!(ctx, "unsafe {{")?;
                ctx.increase_indent();
                writeln!(ctx, "iface.write_bytes(0, 1);")?;
                writeln!(
                    ctx,
                    "iface.cast::<Uint32>().write(::core::mem::size_of::<T>() as Uint32);"
                )?;
                ctx.decrease_indent();
                writeln!(ctx, "}}")?;
                ctx.decrease_indent();
                writeln!(ctx, "}}")?;
                writeln!(ctx)?;
                Ok(true)
            }
            ("stdinc", "SDL_min" | "SDL_max") => {
                writeln!(ctx, "#[inline(always)]")?;
                writeln!(
                    ctx,
                    "pub fn {}<T: Copy + PartialOrd>(x: T, y: T) -> T {{",
                    define.ident
                )?;
                ctx.increase_indent();
                writeln!(
                    ctx,
                    "if x {} y {{ x }} else {{ y }}",
                    if define.ident.as_str() == "SDL_min" {
                        "<"
                    } else {
                        ">"
                    }
                )?;
                ctx.decrease_indent();
                writeln!(ctx, "}}")?;
                writeln!(ctx)?;
                Ok(true)
            }
            ("stdinc", i) if i.starts_with("SDL_PRI") => {
                let in_doc = define.doc.is_some();
                if define.ident.as_str() != "SDL_PRILL_PREFIX"
                    && define.ident.as_str().starts_with("SDL_PRILL")
                {
                    if in_doc {
                        let DefineValue::ExprFollowedBy(_, str) = &define.value else {
                            dbg!(&define.value);
                            unreachable!()
                        };
                        let Some(Value::String(StringLiteral { str, .. })) = str.try_eval(ctx)? else {
                            unreachable!()
                        };
                        define.doc.emit(ctx)?;
                        writeln!(
                            ctx,
                            "pub const {}: *const ::core::ffi::c_char = c\"ll{}\".as_ptr();",
                            define.ident.as_str(),
                            str.to_string_lossy()
                        )?;
                        writeln!(ctx)?;
                    }
                } else {
                    if !in_doc {
                        writeln!(ctx, "#[cfg(not(doc))]")?;
                    };
                    define.emit(ctx)?;
                }
                if !in_doc && define.ident.as_str() == "SDL_PRILL_PREFIX" {
                    let Some(Value::String(StringLiteral { str, .. })) = define.value.try_eval(ctx)?
                    else {
                        unreachable!()
                    };
                    let mut bytes = str.into_bytes_with_nul();
                    let edit = bytes.len() - 1;
                    bytes.push(0);
                    for ch in *b"duxX" {
                        bytes[edit] = ch;
                        writeln!(ctx, "#[cfg(not(doc))]")?;
                        Define {
                            span: Span::none(),
                            doc: None,
                            ident: IdentOrKw::new_inline(format!("SDL_PRILL{}", char::from(ch))),
                            args: None,
                            value: DefineValue::Expr(Expr::Value(Value::String(StringLiteral {
                                span: Span::none(),
                                str: CString::from_vec_with_nul(bytes.clone()).unwrap(),
                            }))),
                            skip: false,
                        }
                        .emit(ctx)?;
                    }
                }
                Ok(true)
            }
            ("stdinc", "SDL_zerop") => {
                define.doc.emit(ctx)?;
                writeln!(ctx, "///")?;
                writeln!(ctx, "/// # Safety")?;
                writeln!(
                    ctx,
                    "/// It must be valid to zero all bytes of `T`, and it must be valid to write a `T` to the memory pointed to by `x`"
                )?;
                writeln!(ctx, "#[inline(always)]")?;
                writeln!(ctx, "pub unsafe fn SDL_zerop<T>(x: *mut T) -> *mut T {{")?;
                ctx.increase_indent();
                writeln!(ctx, "unsafe {{ x.write_bytes(0, 1) }};")?;
                writeln!(ctx, "x")?;
                ctx.decrease_indent();
                writeln!(ctx, "}}")?;
                writeln!(ctx)?;
                Ok(true)
            }
            ("thread", "SDL_CreateThread" | "SDL_CreateThreadWithProperties") => {
                emit_begin_end_thread_function(ctx)?;
                define.emit(ctx)?;
                Ok(true)
            }
            _ => Ok(false),
        };
    }
    Ok(false)
}

fn emit_begin_end_thread_function(ctx: &mut EmitContext) -> EmitResult {
    let btf = Ident::new_inline("SDL_BeginThreadFunction");
    if ctx.lookup_sym(&btf).is_some() {
        return Ok(());
    }
    let etf = Ident::new_inline("SDL_EndThreadFunction");
    let ty = Type::ident_str("SDL_FunctionPointer");

    ctx.register_sym(
        btf,
        None,
        Some(ty.clone()),
        None,
        SymKind::Other,
        false,
        true,
        CanCmp::No,
        CanDefault::No,
    )?;
    ctx.register_sym(
        etf,
        None,
        Some(ty),
        None,
        SymKind::Other,
        false,
        true,
        CanCmp::No,
        CanDefault::No,
    )?;

    let cfg_default = "#[cfg(not(windows))]";
    let cfg_win = "#[cfg(windows)]";
    writeln!(ctx, "{cfg_default}")?;
    writeln!(
        ctx,
        "pub const SDL_BeginThreadFunction: SDL_FunctionPointer = unsafe {{ ::core::mem::transmute::<*const ::core::ffi::c_void, SDL_FunctionPointer>(core::ptr::null()) }};"
    )?;
    writeln!(ctx, "{cfg_default}")?;
    writeln!(
        ctx,
        "pub const SDL_EndThreadFunction: SDL_FunctionPointer = unsafe {{ ::core::mem::transmute::<*const ::core::ffi::c_void, SDL_FunctionPointer>(core::ptr::null()) }};"
    )?;
    writeln!(ctx, "{cfg_win}")?;
    writeln!(ctx, "unsafe extern \"C\" {{")?;
    ctx.increase_indent();
    writeln!(
        ctx,
        "fn _beginthreadex(security: *mut ::core::ffi::c_void, stack_size: ::core::ffi::c_uint, start_address: Option<unsafe extern \"system\" fn(*const ::core::ffi::c_void) -> ::core::ffi::c_uint>, arglist: *mut ::core::ffi::c_void, initflag: ::core::ffi::c_uint, thrdaddr: ::core::ffi::c_uint) -> ::core::primitive::usize;"
    )?;
    writeln!(ctx, "fn _endthreadex(retval: ::core::ffi::c_uint);")?;
    ctx.decrease_indent();
    writeln!(ctx, "}}")?;
    writeln!(ctx, "{cfg_win}")?;
    writeln!(
        ctx,
        "pub const SDL_BeginThreadFunction: SDL_FunctionPointer = unsafe {{ ::core::mem::transmute::<unsafe extern \"C\" fn(*mut ::core::ffi::c_void, ::core::ffi::c_uint, Option<unsafe extern \"system\" fn(*const ::core::ffi::c_void) -> ::core::ffi::c_uint>, *mut ::core::ffi::c_void, ::core::ffi::c_uint, ::core::ffi::c_uint) -> ::core::primitive::usize, SDL_FunctionPointer>(_beginthreadex) }};"
    )?;
    writeln!(ctx, "{cfg_win}")?;
    writeln!(
        ctx,
        "pub const SDL_EndThreadFunction: SDL_FunctionPointer = unsafe {{ ::core::mem::transmute::<unsafe extern \"C\" fn (::core::ffi::c_uint), SDL_FunctionPointer>(_endthreadex) }};"
    )?;
    writeln!(ctx)?;
    Ok(())
}

pub fn patch_emit_macro_call(
    ctx: &mut EmitContext,
    ident: &str,
    call: &FnCall,
) -> Result<bool, EmitErr> {
    if let Some(_guard) = ctx.disable_patch_guard_if_patch_enabled() {
        let module = ctx.module().to_owned();
        return match (module.as_str(), ident) {
            (_, "SDL_COMPILE_TIME_ASSERT") => {
                write!(ctx, "const _: () = ")?;
                call.try_eval(ctx)?.emit(ctx)?;
                writeln!(ctx, ";")?;
                writeln!(ctx)?;
                Ok(true)
            }
            ("openxr", "XR_DEFINE_HANDLE") => {
                let Expr::Ident(arg) = &call.args[0].expr()? else {
                    unreachable!()
                };
                let name = arg.as_str().strip_prefix("Xr").unwrap();
                let doc = format!(
                    "(`sdl3-sys`) Enable a `use-openxr-sys-*` feature to alias this to `{name}` from the `openxr-sys` crate. Otherwise it's an opaque handle."
                );
                integrate(
                    ctx,
                    OPENXR_SYS_CRATE_VERSIONS,
                    |ctx, krate| {
                        writeln!(
                            ctx,
                            r#"#[cfg_attr(all(feature = "nightly", doc), doc(cfg(all())))]"#
                        )?;
                        writeln!(ctx, "/// {doc}")?;
                        writeln!(ctx, "pub type {arg} = ::{krate}::{name};")?;
                        Ok(())
                    },
                    |ctx| {
                        writeln!(
                            ctx,
                            r#"#[cfg_attr(all(feature = "nightly", doc), doc(cfg(all())))]"#
                        )?;
                        writeln!(ctx, "/// {doc}")?;
                        writeln!(ctx, "#[repr(transparent)]")?;
                        writeln!(ctx, "pub struct {arg} {{ _opaque: u64 }}")?;
                        Ok(())
                    },
                )?;
                Ok(true)
            }
            ("vulkan", "VK_DEFINE_HANDLE") => {
                let Expr::Ident(arg) = &call.args[0].expr()? else {
                    unreachable!()
                };
                let name = arg.as_str().strip_prefix("Vk").unwrap();
                let doc = format!(
                    "(`sdl3-sys`) Enable a `use-ash-*` feature to alias this to `vk::{name}` from the `ash` crate. Otherwise it's a pointer to an opaque struct."
                );
                integrate(
                    ctx,
                    VULKAN_CRATE_VERSIONS,
                    |ctx, krate| {
                        writeln!(
                            ctx,
                            r#"#[cfg_attr(all(feature = "nightly", doc), doc(cfg(all())))]"#
                        )?;
                        writeln!(ctx, "/// {doc}")?;
                        writeln!(ctx, "pub type {arg} = ::{krate}::vk::{name};")?;
                        Ok(())
                    },
                    |ctx| {
                        writeln!(
                            ctx,
                            r#"#[cfg_attr(all(feature = "nightly", doc), doc(cfg(all())))]"#
                        )?;
                        writeln!(ctx, "/// {doc}")?;
                        writeln!(ctx, "pub type {arg} = *mut __{arg};")?;
                        writeln!(ctx)?;
                        writeln!(
                            ctx,
                            r#"#[cfg_attr(all(feature = "nightly", doc), doc(cfg(all())))]"#
                        )?;
                        writeln!(ctx, "#[doc(hidden)]")?;
                        writeln!(ctx, "#[repr(C)]")?;
                        writeln!(
                            ctx,
                            "pub struct __{arg} {{ _opaque: [::core::primitive::u8; 0] }}",
                        )?;
                        Ok(())
                    },
                )?;
                Ok(true)
            }
            ("vulkan", "VK_DEFINE_NON_DISPATCHABLE_HANDLE") => {
                let Expr::Ident(arg) = &call.args[0].expr()? else {
                    panic!()
                };
                let name = arg.as_str().strip_prefix("Vk").unwrap();
                let doc = format!(
                    "(`sdl3-sys`) Enable a `use-ash-*` feature to alias this to `vk::{name}` from the `ash` crate. Otherwise it's a target dependent opaque type."
                );
                integrate(
                    ctx,
                    VULKAN_CRATE_VERSIONS,
                    |ctx, krate| {
                        writeln!(
                            ctx,
                            r#"#[cfg_attr(all(feature = "nightly", doc), doc(cfg(all())))]"#
                        )?;
                        writeln!(ctx, "/// {doc}")?;
                        writeln!(ctx, "pub type {arg} = ::{krate}::vk::{name};")?;
                        Ok(())
                    },
                    |ctx| {
                        writeln!(ctx, r#"#[cfg(target_pointer_width = "64")]"#)?;
                        writeln!(
                            ctx,
                            r#"#[cfg_attr(all(feature = "nightly", doc), doc(cfg(all())))]"#
                        )?;
                        writeln!(ctx, "pub type {arg} = *mut __{arg};")?;
                        writeln!(ctx)?;
                        writeln!(ctx, r#"#[cfg(target_pointer_width = "64")]"#)?;
                        writeln!(ctx, "#[doc(hidden)]")?;
                        writeln!(ctx, "#[repr(C)]")?;
                        writeln!(
                            ctx,
                            "pub struct __{arg} {{ _opaque: [::core::primitive::u8; 0] }}",
                        )?;
                        writeln!(ctx)?;
                        writeln!(ctx, r#"#[cfg(not(target_pointer_width = "64"))]"#)?;
                        writeln!(
                            ctx,
                            r#"#[cfg_attr(all(feature = "nightly", doc), doc(cfg(all())))]"#
                        )?;
                        writeln!(ctx, "/// {doc}")?;
                        writeln!(ctx, "pub type {arg} = ::core::primitive::u64;")?;
                        Ok(())
                    },
                )?;
                Ok(true)
            }
            ("wgpu", "WGPU_OBJECT_ATTRIBUTE") => {
                let Expr::Ident(arg) = &call.args[0].expr()? else {
                    unreachable!()
                };
                writeln!(
                    ctx,
                    r#"#[cfg_attr(all(feature = "nightly", doc), doc(cfg(all())))]"#
                )?;
                writeln!(ctx, "pub type {arg} = *mut __{arg};")?;
                writeln!(ctx)?;
                writeln!(ctx, "#[doc(hidden)]")?;
                writeln!(ctx, "#[repr(C)]")?;
                writeln!(
                    ctx,
                    "pub struct __{arg} {{ _opaque: [::core::primitive::u8; 0] }}",
                )?;
                Ok(true)
            }
            _ => Ok(false),
        };
    }
    Ok(false)
}

pub fn patch_eval_macro_call(
    ctx: &EmitContext,
    ident: &str,
    call: &FnCall,
) -> Result<Option<Value>, EmitErr> {
    match ident {
        "defined" if ctx.is_preproc_eval_mode() => {
            let args = &*call.args;
            let err = || {
                Err(ParseErr::new(
                    call.span(),
                    "defined() in #if takes one argument of type ident",
                )
                .into())
            };
            if args.len() != 1 {
                return err();
            }
            let ExprNoCommaOrType::ExprNoComma(Expr::Ident(define)) = &args[0] else {
                return err();
            };
            let define = define.clone().try_into()?;
            if ctx.preproc_state().borrow().is_target_define(&define) {
                Ok(Some(Value::TargetDependent(DefineState::one(define))))
            } else if ctx.preproc_state().borrow().is_defined(&define)? {
                Ok(Some(Value::Bool(true)))
            } else {
                Ok(Some(Value::Bool(false)))
            }
        }
        "SDL_COMPILE_TIME_ASSERT" => match call.args[1].expr()?.try_eval(ctx)? {
            Some(Value::RustCode(mut rc)) if call.args.len() == 2 => {
                rc.value.insert_str(0, "::core::assert!(");
                rc.value.push(')');
                rc.ty = Type::void();
                Ok(Some(Value::RustCode(rc)))
            }
            _ => Err(ParseErr::new(call.span(), "invalid assert").into()),
        },
        "SDL_HAS_BUILTIN" => {
            let args = &*call.args;
            let err = || {
                Err(ParseErr::new(
                    call.span(),
                    "SDL_HAS_BUILTIN takes one argument of type ident",
                )
                .into())
            };
            if args.len() != 1 {
                return err();
            }
            let Expr::Ident(builtin) = &args[0].expr()? else {
                return err();
            };
            Ok(Some(Value::Bool(match builtin.as_str() {
                "__atomic_signal_fence"
                | "__atomic_thread_fence"
                | "__builtin_add_overflow"
                | "__builtin_mul_overflow" => false,
                _ => return Err(ParseErr::new(builtin.span(), "unknown builtin").into()),
            })))
        }
        "SDL_HAS_EXTENSION" => {
            let args = &*call.args;
            let err = || {
                Err(ParseErr::new(
                    call.span(),
                    "SDL_HAS_EXTENSION takes one argument of type ident",
                )
                .into())
            };
            if args.len() != 1 {
                return err();
            }
            let Expr::Ident(builtin) = &args[0].expr()? else {
                return err();
            };
            Ok(Some(Value::Bool(match builtin.as_str() {
                "c_countof" => false, // only used in code we don't need for now
                _ => return Err(ParseErr::new(builtin.span(), "unknown extension").into()),
            })))
        }
        "SDL_SINT64_C" => {
            assert!(call.args.len() == 1);
            let Some(arg) = call.args[0].expr()?.try_eval(ctx)? else {
                return Ok(None);
            };
            Ok(Some(match arg {
                Value::I32(i) => Value::I64(i as i64),
                Value::U31(u) | Value::U32(u) => Value::I64(u as i64),
                Value::I64(i) => Value::I64(i),
                Value::U63(u) | Value::U64(u) => Value::I64(u as i64),
                _ => todo!(),
            }))
        }
        "SDL_UINT64_C" => {
            assert!(call.args.len() == 1);
            let Some(arg) = call.args[0].expr()?.try_eval(ctx)? else {
                return Ok(None);
            };
            Ok(Some(match arg {
                Value::I32(i) => Value::U64(i as u64),
                Value::U31(u) | Value::U32(u) => Value::U64(u as u64),
                Value::I64(i) => Value::U64(i as u64),
                Value::U63(u) | Value::U64(u) => Value::U64(u),
                _ => todo!(),
            }))
        }
        "SDL_const_cast" | "SDL_reinterpret_cast" | "SDL_static_cast" => todo!(),
        _ => Ok(None),
    }
}

pub fn patch_emit_struct_or_union(
    ctx: &mut EmitContext,
    ident: &str,
    s: &StructOrUnion,
) -> Result<bool, EmitErr> {
    if let Some(_guard) = ctx.disable_patch_guard_if_patch_enabled() {
        let module = ctx.module().to_owned();
        return match (module.as_str(), ident) {
            ("textengine", "TTF_TextData" | "TTF_TextEngine") => {
                TypeDef {
                    span: Span::none(),
                    doc: None,
                    ident: s.ident.as_ref().unwrap().clone(),
                    ty: Type {
                        span: Span::none(),
                        is_const: false,
                        ty: TypeEnum::Struct(Box::new(s.clone())),
                    },
                    kind: TypeDefKind::Alias,
                }
                .emit(ctx)?;
                Ok(true)
            }
            _ => Ok(false),
        };
    }
    Ok(false)
}

pub fn patch_emit_opaque_struct(
    ctx: &mut EmitContext,
    ident: &str,
    s: &StructSym,
) -> Result<bool, EmitErr> {
    if let Some(_guard) = ctx.disable_patch_guard_if_patch_enabled() {
        let module = ctx.module().to_string();
        return match (module.as_str(), ident) {
            ("vulkan", "VkAllocationCallbacks") => {
                let name = s.ident.as_str().strip_prefix("Vk").unwrap();
                let doc = format!(
                    "(`sdl3-sys`) Enable a `use-ash-*` feature to alias this to `vk::{name}::<'static>` from the `ash` crate. Otherwise it's an opaque type. {}",
                    "<div class=\"warning\">The `'static` lifetime is too long. `ash` requires a lifetime for this, but as it's a C ffi type there's no way for `sdl3-sys` to set the correct lifetime.</div>"
                );
                integrate(
                    ctx,
                    VULKAN_CRATE_VERSIONS,
                    |ctx, krate| {
                        writeln!(
                            ctx,
                            r#"#[cfg_attr(all(feature = "nightly", doc), doc(cfg(all())))]"#
                        )?;
                        writeln!(ctx, "/// {doc}")?;
                        writeln!(ctx, "pub type Vk{name} = ::{krate}::vk::{name}::<'static>;")?;
                        Ok(())
                    },
                    |ctx| {
                        writeln!(
                            ctx,
                            r#"#[cfg_attr(all(feature = "nightly", doc), doc(cfg(all())))]"#
                        )?;
                        writeln!(ctx, "/// {doc}")?;
                        writeln!(ctx, "#[repr(C)]")?;
                        writeln!(
                            ctx,
                            "pub struct Vk{name} {{ _opaque: [::core::primitive::u8; 0] }}"
                        )?;
                        Ok(())
                    },
                )?;
                Ok(true)
            }
            _ => Ok(false),
        };
    }
    Ok(false)
}

pub fn patch_emit_type_def(
    ctx: &mut EmitContext,
    ident: &str,
    td: &TypeDef,
) -> Result<bool, EmitErr> {
    if let Some(_guard) = ctx.disable_patch_guard_if_patch_enabled() {
        let module = ctx.module().to_owned();
        return match (module.as_str(), ident) {
            ("events", "SDL_Event") => {
                writeln!(ctx, "impl SDL_Event {{")?;
                ctx.increase_indent();
                writeln!(ctx, "/// Get the type of this event")?;
                writeln!(ctx, "#[inline(always)]")?;
                writeln!(ctx, "pub const fn event_type(&self) -> SDL_EventType {{")?;
                ctx.increase_indent();
                writeln!(ctx, "SDL_EventType(unsafe {{ self.r#type }})")?;
                ctx.decrease_indent();
                writeln!(ctx, "}}")?;
                ctx.decrease_indent();
                writeln!(ctx, "}}")?;
                writeln!(ctx)?;
                Ok(false)
            }
            ("gamepad", "SDL_GamepadBinding") => {
                ctx.write_str(str_block! {r#"
                    #[cfg(feature = "debug-impls")]
                    impl ::core::fmt::Debug for SDL_GamepadBinding {
                        fn fmt(&self, f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
                            let mut s = f.debug_struct("SDL_GamepadBinding");
                            s.field("input_type", &self.input_type);
                            match self.input_type {
                                SDL_GamepadBindingType::BUTTON => { s.field("input.button", unsafe { &self.input.button }); },
                                SDL_GamepadBindingType::AXIS => { s.field("input.axis", unsafe { &self.input.axis }); },
                                SDL_GamepadBindingType::HAT => { s.field("input.hat", unsafe { &self.input.hat }); },
                                _ => (),
                            }
                            s.field("output_type", &self.output_type);
                            match self.output_type {
                                SDL_GamepadBindingType::BUTTON => { s.field("output.button", unsafe { &self.output.button }); },
                                SDL_GamepadBindingType::AXIS => { s.field("output.axis", unsafe { &self.output.axis }); },
                                _ => (),
                            }
                            s.finish()
                        }
                    }

                "#})?;
                Ok(false)
            }
            ("guid", "SDL_GUID") => {
                let mut td = td.clone();
                let TypeEnum::Struct(s) = &mut td.ty.ty else {
                    unreachable!()
                };
                s.manual_debug_impl = true;
                td.emit(ctx)?;

                writeln!(ctx, r#"#[cfg(feature = "debug-impls")]"#)?;
                writeln!(ctx, "impl ::core::fmt::Debug for SDL_GUID {{")?;
                ctx.increase_indent();
                writeln!(
                    ctx,
                    "fn fmt(&self, f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {{"
                )?;
                ctx.increase_indent();
                writeln!(ctx, r#"write!(f, "SDL_GUID({{self}})")"#)?;
                ctx.decrease_indent();
                writeln!(ctx, "}}")?;
                ctx.decrease_indent();
                writeln!(ctx, "}}")?;
                writeln!(ctx)?;

                writeln!(
                    ctx,
                    r#"#[cfg(any(feature = "display-impls", feature = "debug-impls"))]"#
                )?;
                writeln!(ctx, "impl ::core::fmt::Display for SDL_GUID {{")?;
                ctx.increase_indent();
                writeln!(
                    ctx,
                    "fn fmt(&self, f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {{"
                )?;
                ctx.increase_indent();
                writeln!(ctx, "for byte in self.data {{")?;
                ctx.increase_indent();
                writeln!(ctx, r#"write!(f, "{{byte:02x}}")?;"#)?;
                ctx.decrease_indent();
                writeln!(ctx, "}}")?;
                writeln!(ctx, "Ok(())")?;
                ctx.decrease_indent();
                writeln!(ctx, "}}")?;
                ctx.decrease_indent();
                writeln!(ctx, "}}")?;
                writeln!(ctx)?;
                Ok(true)
            }
            (
                "openxr",
                "XrResult" | "XrSessionCreateInfo" | "XrStructureType" | "XrSwapchainCreateInfo",
            ) => {
                let name = ident.strip_prefix("Xr").unwrap();
                let mut td = td.clone();
                if td.doc.is_none() {
                    td.doc = Some(DocComment::default());
                }
                td.doc.as_mut().unwrap().add_note(format!(
                    "Enable a `use-openxr-sys-*` feature to alias this to `{name}` from the `openxr-sys` crate."
                ));
                let td = &td;
                integrate(
                    ctx,
                    OPENXR_SYS_CRATE_VERSIONS,
                    |ctx, krate| {
                        writeln!(
                            ctx,
                            r#"#[cfg_attr(all(feature = "nightly", doc), doc(cfg(all())))]"#
                        )?;
                        td.doc.emit(ctx)?;
                        if let TypeEnum::Enum(e) = &td.ty.ty {
                            e.emit_known_values_doc(ctx, true)?
                        }
                        writeln!(ctx, "pub type {ident} = ::{krate}::{name};")?;
                        Ok(())
                    },
                    |ctx| td.emit(ctx),
                )?;
                Ok(true)
            }
            ("system", "MSG") => {
                let doc = "(`sdl3-sys`) Enable a `use-windows-sys-*` feature to alias this to `MSG` from the `windows-sys` crate. Otherwise it's an opaque struct.";
                integrate(
                    ctx,
                    WINDOWS_CRATE_VERSIONS,
                    |ctx, krate| {
                        writeln!(
                            ctx,
                            r#"#[cfg_attr(all(feature = "nightly", doc), doc(cfg(windows)))]"#
                        )?;
                        writeln!(ctx, "/// {doc}")?;
                        writeln!(
                            ctx,
                            "pub type MSG = ::{krate}::Win32::UI::WindowsAndMessaging::MSG;"
                        )?;
                        Ok(())
                    },
                    |ctx| {
                        writeln!(
                            ctx,
                            r#"#[cfg_attr(all(feature = "nightly", doc), doc(cfg(windows)))]"#
                        )?;
                        writeln!(ctx, "/// {doc}")?;
                        td.emit(ctx)?;
                        Ok(())
                    },
                )?;
                Ok(true)
            }
            ("system", "XEvent") => {
                let doc = "(`sdl3-sys`) Enable either a `use-x11-*` or a `use-x11-dl-*` feature to alias this to `XEvent` from the `x11` or `x11-dl` crates, respectively (unix only). Otherwise it's an opaque struct.";
                integrate(
                    ctx,
                    X11_CRATE_VERSIONS,
                    |ctx, krate| {
                        writeln!(ctx, "#[cfg(unix)]")?;
                        writeln!(
                            ctx,
                            r#"#[cfg_attr(all(feature = "nightly", doc), doc(cfg(all())))]"#
                        )?;
                        writeln!(ctx, "/// {doc}")?;
                        writeln!(ctx, "pub type XEvent = ::{krate}::xlib::XEvent;")?;
                        writeln!(ctx)?;
                        writeln!(ctx, "#[cfg(not(unix))]")?;
                        writeln!(
                            ctx,
                            r#"#[cfg_attr(all(feature = "nightly", doc), doc(cfg(all())))]"#
                        )?;
                        writeln!(ctx, "/// {doc}")?;
                        td.emit(ctx)?;
                        Ok(())
                    },
                    |ctx| {
                        writeln!(
                            ctx,
                            r#"#[cfg_attr(all(feature = "nightly", doc), doc(cfg(all())))]"#
                        )?;
                        writeln!(ctx, "/// {doc}")?;
                        td.emit(ctx)?;
                        Ok(())
                    },
                )?;
                Ok(true)
            }
            ("ttf", "TTF_TextData" | "TTF_TextEngine") => {
                td.doc.emit(ctx)?;
                writeln!(ctx, "pub use super::textengine::{};", td.ident)?;
                writeln!(ctx)?;
                Ok(true)
            }
            _ => Ok(false),
        };
    }
    Ok(false)
}
