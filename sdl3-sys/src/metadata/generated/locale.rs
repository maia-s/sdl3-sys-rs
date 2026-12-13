//! Metadata for items in the `crate::locale` module

use super::*;

pub const METADATA_SDL_Locale: Struct = Struct {
    module: "locale",
    kind: StructKind::Struct,
    name: "SDL_Locale",
    doc: Some(
        "A struct to provide locale data.\n\nLocale data is split into a spoken language, like English, and an optional\ncountry, like Canada.\n\nLanguage strings are ISO-639 language specifiers (such as \"en\" for English,\n\"de\" for German, etc). Country strings are ISO-3166 country codes (such as\n\"US\" for the United States, \"CA\" for Canada, etc). The country might be\nNULL if there's no specific guidance on them (so you might have `{ \"en\",\n\"US\" }` for American English, but `{ \"en\", NULL }` means \"English language,\ngenerically\"). Language strings are never NULL.\n\nPlease note that not all of these strings are 2 characters; some are three\nor more.\n\n## Availability\nThis struct is available since SDL 3.2.0.\n\n## See also\n- [`SDL_GetPreferredLocales`]\n",
    ),
    available_since: Some(SDL_VERSIONNUM(3, 2, 0)),
    fields: &[
        Field {
            name: "language",
            doc: Some("A language name, like \"en\" for English.\n"),
            available_since: None,
            ty: "*const ::core::ffi::c_char",
        },
        Field {
            name: "country",
            doc: Some("A country, like \"US\" for America. Can be NULL.\n"),
            available_since: None,
            ty: "*const ::core::ffi::c_char",
        },
    ],
};
