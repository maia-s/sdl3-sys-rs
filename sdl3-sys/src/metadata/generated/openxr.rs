//! Metadata for items in the `crate::openxr` module

use super::*;

pub const METADATA_XrStructureType: Group = Group {
    module: "openxr",
    kind: GroupKind::Enum,
    name: "XrStructureType",
    short_name: "XrStructureType",
    doc: Some(
        "## Notes for `sdl3-sys`\nEnable a `use-openxr-sys-*` feature to alias this to `StructureType` from the `openxr-sys` crate.\n",
    ),
    available_since: None,
    values: &[
        GroupValue {
            name: "XR_TYPE_SESSION_CREATE_INFO",
            short_name: "SESSION_CREATE_INFO",
            doc: None,
            available_since: None,
        },
        GroupValue {
            name: "XR_TYPE_SWAPCHAIN_CREATE_INFO",
            short_name: "SWAPCHAIN_CREATE_INFO",
            doc: None,
            available_since: None,
        },
    ],
};
pub const METADATA_XrResult: Group = Group {
    module: "openxr",
    kind: GroupKind::Enum,
    name: "XrResult",
    short_name: "XrResult",
    doc: Some(
        "## Notes for `sdl3-sys`\nEnable a `use-openxr-sys-*` feature to alias this to `Result` from the `openxr-sys` crate.\n",
    ),
    available_since: None,
    values: &[
        GroupValue {
            name: "XR_ERROR_FUNCTION_UNSUPPORTED",
            short_name: "ERROR_FUNCTION_UNSUPPORTED",
            doc: None,
            available_since: None,
        },
        GroupValue {
            name: "XR_ERROR_HANDLE_INVALID",
            short_name: "ERROR_HANDLE_INVALID",
            doc: None,
            available_since: None,
        },
    ],
};
pub const METADATA_XrSessionCreateInfo: Struct = Struct {
    module: "openxr",
    kind: StructKind::Struct,
    name: "XrSessionCreateInfo",
    doc: Some(
        "## Notes for `sdl3-sys`\nEnable a `use-openxr-sys-*` feature to alias this to `SessionCreateInfo` from the `openxr-sys` crate.\n",
    ),
    available_since: None,
    fields: &[
        Field {
            name: "r#type",
            doc: None,
            available_since: None,
            ty: "XrStructureType",
        },
        Field {
            name: "next",
            doc: None,
            available_since: None,
            ty: "*const ::core::ffi::c_void",
        },
    ],
};
pub const METADATA_XrSwapchainCreateInfo: Struct = Struct {
    module: "openxr",
    kind: StructKind::Struct,
    name: "XrSwapchainCreateInfo",
    doc: Some(
        "## Notes for `sdl3-sys`\nEnable a `use-openxr-sys-*` feature to alias this to `SwapchainCreateInfo` from the `openxr-sys` crate.\n",
    ),
    available_since: None,
    fields: &[
        Field {
            name: "r#type",
            doc: None,
            available_since: None,
            ty: "XrStructureType",
        },
        Field {
            name: "next",
            doc: None,
            available_since: None,
            ty: "*const ::core::ffi::c_void",
        },
    ],
};
