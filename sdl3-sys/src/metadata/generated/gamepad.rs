//! Metadata for items in the `crate::gamepad` module

use super::*;

pub const METADATA_SDL_PROP_GAMEPAD_CONTAINER_ID_STRING: Property = Property {
    module: "gamepad",
    name: "SDL_PROP_GAMEPAD_CONTAINER_ID_STRING",
    short_name: "GAMEPAD_CONTAINER_ID_STRING",
    value: crate::gamepad::SDL_PROP_GAMEPAD_CONTAINER_ID_STRING,
    ty: PropertyType::STRING,
    doc: None,
    available_since: None,
};
pub const METADATA_SDL_PROP_GAMEPAD_CAP_MONO_LED_BOOLEAN: Property = Property {
    module: "gamepad",
    name: "SDL_PROP_GAMEPAD_CAP_MONO_LED_BOOLEAN",
    short_name: "GAMEPAD_CAP_MONO_LED_BOOLEAN",
    value: crate::gamepad::SDL_PROP_GAMEPAD_CAP_MONO_LED_BOOLEAN,
    ty: PropertyType::BOOLEAN,
    doc: None,
    available_since: None,
};
pub const METADATA_SDL_PROP_GAMEPAD_CAP_RGB_LED_BOOLEAN: Property = Property {
    module: "gamepad",
    name: "SDL_PROP_GAMEPAD_CAP_RGB_LED_BOOLEAN",
    short_name: "GAMEPAD_CAP_RGB_LED_BOOLEAN",
    value: crate::gamepad::SDL_PROP_GAMEPAD_CAP_RGB_LED_BOOLEAN,
    ty: PropertyType::BOOLEAN,
    doc: None,
    available_since: None,
};
pub const METADATA_SDL_PROP_GAMEPAD_CAP_PLAYER_LED_BOOLEAN: Property = Property {
    module: "gamepad",
    name: "SDL_PROP_GAMEPAD_CAP_PLAYER_LED_BOOLEAN",
    short_name: "GAMEPAD_CAP_PLAYER_LED_BOOLEAN",
    value: crate::gamepad::SDL_PROP_GAMEPAD_CAP_PLAYER_LED_BOOLEAN,
    ty: PropertyType::BOOLEAN,
    doc: None,
    available_since: None,
};
pub const METADATA_SDL_PROP_GAMEPAD_CAP_RUMBLE_BOOLEAN: Property = Property {
    module: "gamepad",
    name: "SDL_PROP_GAMEPAD_CAP_RUMBLE_BOOLEAN",
    short_name: "GAMEPAD_CAP_RUMBLE_BOOLEAN",
    value: crate::gamepad::SDL_PROP_GAMEPAD_CAP_RUMBLE_BOOLEAN,
    ty: PropertyType::BOOLEAN,
    doc: None,
    available_since: None,
};
pub const METADATA_SDL_PROP_GAMEPAD_CAP_TRIGGER_RUMBLE_BOOLEAN: Property = Property {
    module: "gamepad",
    name: "SDL_PROP_GAMEPAD_CAP_TRIGGER_RUMBLE_BOOLEAN",
    short_name: "GAMEPAD_CAP_TRIGGER_RUMBLE_BOOLEAN",
    value: crate::gamepad::SDL_PROP_GAMEPAD_CAP_TRIGGER_RUMBLE_BOOLEAN,
    ty: PropertyType::BOOLEAN,
    doc: None,
    available_since: None,
};
pub const METADATA_SDL_PROP_GAMEPAD_SYSTEM_GUIDE_BUTTON_BOOLEAN: Property = Property {
    module: "gamepad",
    name: "SDL_PROP_GAMEPAD_SYSTEM_GUIDE_BUTTON_BOOLEAN",
    short_name: "GAMEPAD_SYSTEM_GUIDE_BUTTON_BOOLEAN",
    value: crate::gamepad::SDL_PROP_GAMEPAD_SYSTEM_GUIDE_BUTTON_BOOLEAN,
    ty: PropertyType::BOOLEAN,
    doc: None,
    available_since: None,
};
pub const METADATA_SDL_GamepadType: Group = Group {
    module: "gamepad",
    kind: GroupKind::Enum,
    name: "SDL_GamepadType",
    short_name: "GamepadType",
    doc: Some(
        "Standard gamepad types.\n\nThis type does not necessarily map to first-party controllers from\nMicrosoft/Sony/Nintendo/etc.; in many cases, third-party controllers can\nreport as these, either because they were designed for a specific console,\nor they simply most closely match that console's controllers (does it have\nA/B/X/Y buttons or X/O/Square/Triangle? Does it have a touchpad? etc).\n\nEach gamepad type has a minimum set of features that they're supposed to\noffer, but application developers should note that the gamepad type could\nbe misreported; SDL relies on various heuristics for gamepad type detection\nwhen it's not specified, and not all physical gamepads can be reliably\ndistinguished.\n\nFace buttons are listed in the description comments in\nSouth/East/West/North order where applicable.\n",
    ),
    available_since: None,
    values: &[
        GroupValue {
            name: "SDL_GAMEPAD_TYPE_UNKNOWN",
            short_name: "UNKNOWN",
            doc: Some("Not a gamepad / error / etc.\n"),
            available_since: None,
        },
        GroupValue {
            name: "SDL_GAMEPAD_TYPE_STANDARD",
            short_name: "STANDARD",
            doc: Some("A non-specific gamepad with no particular guarantees\n"),
            available_since: None,
        },
        GroupValue {
            name: "SDL_GAMEPAD_TYPE_XBOX360",
            short_name: "XBOX360",
            doc: Some(
                "Official XBox 360 gamepad or compatible third-party controller. At least A/B/X/Y, d-pad, two bumpers, two clickable sticks, two analog triggers, back, start, and guide\n",
            ),
            available_since: None,
        },
        GroupValue {
            name: "SDL_GAMEPAD_TYPE_XBOXONE",
            short_name: "XBOXONE",
            doc: Some(
                "Official XBox One gamepad or compatible third-party controller. At least A/B/X/Y, d-pad, two bumpers, two clickable sticks, two analog triggers, view, menu, and guide\n",
            ),
            available_since: None,
        },
        GroupValue {
            name: "SDL_GAMEPAD_TYPE_PS3",
            short_name: "PS3",
            doc: Some(
                "Official DualShock 3 or compatible third-party controller. At least Cross/Circle/Square/Triangle, d-pad, two bumpers, two clickable sticks, two analog triggers, select, start, guide\n",
            ),
            available_since: None,
        },
        GroupValue {
            name: "SDL_GAMEPAD_TYPE_PS4",
            short_name: "PS4",
            doc: Some(
                "Official DualShock 4 or compatible third-party controller. At least Cross/Circle/Square/Triangle, d-pad, two bumpers, two clickable sticks, two analog triggers, share, start, touchpad, guide\n",
            ),
            available_since: None,
        },
        GroupValue {
            name: "SDL_GAMEPAD_TYPE_PS5",
            short_name: "PS5",
            doc: Some(
                "Official DualSense or compatible third-party controller. At least Cross/Circle/Square/Triangle, d-pad, two bumpers, two clickable sticks, two adaptive triggers, create, start, touchpad, guide, mic\n",
            ),
            available_since: None,
        },
        GroupValue {
            name: "SDL_GAMEPAD_TYPE_NINTENDO_SWITCH_PRO",
            short_name: "NINTENDO_SWITCH_PRO",
            doc: Some(
                "A Nintendo Switch Pro controller or compatible third-party controller. At least B/A/Y/X face buttons, d-pad, two bumpers, two clickable sticks, two triggers (digital or better), -, +, and guide\n",
            ),
            available_since: None,
        },
        GroupValue {
            name: "SDL_GAMEPAD_TYPE_NINTENDO_SWITCH_JOYCON_LEFT",
            short_name: "NINTENDO_SWITCH_JOYCON_LEFT",
            doc: None,
            available_since: None,
        },
        GroupValue {
            name: "SDL_GAMEPAD_TYPE_NINTENDO_SWITCH_JOYCON_RIGHT",
            short_name: "NINTENDO_SWITCH_JOYCON_RIGHT",
            doc: None,
            available_since: None,
        },
        GroupValue {
            name: "SDL_GAMEPAD_TYPE_NINTENDO_SWITCH_JOYCON_PAIR",
            short_name: "NINTENDO_SWITCH_JOYCON_PAIR",
            doc: None,
            available_since: None,
        },
        GroupValue {
            name: "SDL_GAMEPAD_TYPE_GAMECUBE",
            short_name: "GAMECUBE",
            doc: Some(
                "A Nintendo GameCube or compatible third party controller. This has at least A/X/B/Y, d-pad, one bumper, two sticks, two analog triggers, and start button, but may have more controls mapped.\n",
            ),
            available_since: None,
        },
        GroupValue {
            name: "SDL_GAMEPAD_TYPE_STEAM",
            short_name: "STEAM",
            doc: None,
            available_since: None,
        },
        GroupValue {
            name: "SDL_GAMEPAD_TYPE_NES",
            short_name: "NES",
            doc: Some("At least B/A, d-pad, select, start\n"),
            available_since: None,
        },
        GroupValue {
            name: "SDL_GAMEPAD_TYPE_SNES",
            short_name: "SNES",
            doc: Some("At least B/A/Y/X, two bumpers, d-pad, select, start\n"),
            available_since: None,
        },
        GroupValue {
            name: "SDL_GAMEPAD_TYPE_N64",
            short_name: "N64",
            doc: Some(
                "An official N64-style controller (such as N64 NSO gamepad) or third party equivalent, such as via an N64-to-usb adapter.\n",
            ),
            available_since: None,
        },
        GroupValue {
            name: "SDL_GAMEPAD_TYPE_WII",
            short_name: "WII",
            doc: Some(
                "An official Wii Remote or third party equivalent. At least A/B/1/2, d-pad, -/+, and guide. (If a nunchuk is attached, a left stick and \"C\"/\"Z\" buttons, mapped to the left shoulder and left trigger)\n",
            ),
            available_since: None,
        },
        GroupValue {
            name: "SDL_GAMEPAD_TYPE_SEGA_GENESIS",
            short_name: "SEGA_GENESIS",
            doc: Some(
                "An official Sega Genesis-styled or Saturn-styled controller, such as a Sega Nintendo Switch Online controller, or a third-party equivalent, such as via an adapter. At least d-pad, start, A/B face buttons, and a \"C\" button (mapped to the right trigger). The 6-button variant also exposes X/Y face buttons, a \"Z\" button (mapped to the right shoulder), and a \"mode\" aka \"select\" button. Sega Saturn gamepads also have \"L\" and \"R\" buttons (mapped to the left shoulder and left trigger)\n",
            ),
            available_since: None,
        },
        GroupValue {
            name: "SDL_GAMEPAD_TYPE_COUNT",
            short_name: "COUNT",
            doc: None,
            available_since: None,
        },
    ],
};
pub const METADATA_SDL_GamepadButton: Group = Group {
    module: "gamepad",
    kind: GroupKind::Enum,
    name: "SDL_GamepadButton",
    short_name: "GamepadButton",
    doc: Some(
        "The list of buttons available on a gamepad\n\nFor controllers that use a diamond pattern for the face buttons, the\nsouth/east/west/north buttons below correspond to the locations in the\ndiamond pattern. For Xbox controllers, this would be A/B/X/Y, for Nintendo\nSwitch controllers, this would be B/A/Y/X, for GameCube controllers this\nwould be A/X/B/Y, for PlayStation controllers this would be\nCross/Circle/Square/Triangle.\n\nGamepads which use a Sega Genesis-style layout (3 button or 6-button both)\nshould map the bottom (or only) row to South, East, and Right Trigger, and\nthe top row to West, North, and Right Button. L and R, if present, should\nbe mapped to Left Button and Left Trigger respectively.\n\nFor controllers that don't use a diamond pattern for the face buttons, the\nsouth/east/west/north buttons indicate the buttons labeled A, B, C, D, or\n1, 2, 3, 4, or for controllers that aren't labeled, they are the primary,\nsecondary, etc. buttons.\n\nThe activate action is often the south button and the cancel action is\noften the east button, but in some regions and on some gamepads this is\nreversed, so your game should allow remapping actions based on user\npreferences, and you should check the gamepad type and region for the\ndefault mapping.\n\nOn some controllers, what would conventionally be considered buttons are\ninstead considered axes by SDL, such as the R and C buttons on the genesis\ncontroller, or the ZL and ZR buttons on the Switch Pro controller.\n\nYou can query the labels for the face buttons using\n[`SDL_GetGamepadButtonLabel()`]\n\n## Availability\nThis enum is available since SDL 3.2.0.\n",
    ),
    available_since: Some(SDL_VERSIONNUM(3, 2, 0)),
    values: &[
        GroupValue {
            name: "SDL_GAMEPAD_BUTTON_INVALID",
            short_name: "INVALID",
            doc: None,
            available_since: None,
        },
        GroupValue {
            name: "SDL_GAMEPAD_BUTTON_SOUTH",
            short_name: "SOUTH",
            doc: Some("Bottom face button (e.g. Xbox A button)\n"),
            available_since: None,
        },
        GroupValue {
            name: "SDL_GAMEPAD_BUTTON_EAST",
            short_name: "EAST",
            doc: Some("Right face button (e.g. Xbox B button)\n"),
            available_since: None,
        },
        GroupValue {
            name: "SDL_GAMEPAD_BUTTON_WEST",
            short_name: "WEST",
            doc: Some("Left face button (e.g. Xbox X button)\n"),
            available_since: None,
        },
        GroupValue {
            name: "SDL_GAMEPAD_BUTTON_NORTH",
            short_name: "NORTH",
            doc: Some("Top face button (e.g. Xbox Y button)\n"),
            available_since: None,
        },
        GroupValue {
            name: "SDL_GAMEPAD_BUTTON_BACK",
            short_name: "BACK",
            doc: None,
            available_since: None,
        },
        GroupValue {
            name: "SDL_GAMEPAD_BUTTON_GUIDE",
            short_name: "GUIDE",
            doc: None,
            available_since: None,
        },
        GroupValue {
            name: "SDL_GAMEPAD_BUTTON_START",
            short_name: "START",
            doc: None,
            available_since: None,
        },
        GroupValue {
            name: "SDL_GAMEPAD_BUTTON_LEFT_STICK",
            short_name: "LEFT_STICK",
            doc: None,
            available_since: None,
        },
        GroupValue {
            name: "SDL_GAMEPAD_BUTTON_RIGHT_STICK",
            short_name: "RIGHT_STICK",
            doc: None,
            available_since: None,
        },
        GroupValue {
            name: "SDL_GAMEPAD_BUTTON_LEFT_SHOULDER",
            short_name: "LEFT_SHOULDER",
            doc: None,
            available_since: None,
        },
        GroupValue {
            name: "SDL_GAMEPAD_BUTTON_RIGHT_SHOULDER",
            short_name: "RIGHT_SHOULDER",
            doc: None,
            available_since: None,
        },
        GroupValue {
            name: "SDL_GAMEPAD_BUTTON_DPAD_UP",
            short_name: "DPAD_UP",
            doc: None,
            available_since: None,
        },
        GroupValue {
            name: "SDL_GAMEPAD_BUTTON_DPAD_DOWN",
            short_name: "DPAD_DOWN",
            doc: None,
            available_since: None,
        },
        GroupValue {
            name: "SDL_GAMEPAD_BUTTON_DPAD_LEFT",
            short_name: "DPAD_LEFT",
            doc: None,
            available_since: None,
        },
        GroupValue {
            name: "SDL_GAMEPAD_BUTTON_DPAD_RIGHT",
            short_name: "DPAD_RIGHT",
            doc: None,
            available_since: None,
        },
        GroupValue {
            name: "SDL_GAMEPAD_BUTTON_MISC1",
            short_name: "MISC1",
            doc: Some(
                "Additional button (e.g. Xbox Series X share button, PS5 microphone button, Nintendo Switch Pro capture button, Steam Controller QAM button, Amazon Luna microphone button, Google Stadia capture button)\n",
            ),
            available_since: None,
        },
        GroupValue {
            name: "SDL_GAMEPAD_BUTTON_RIGHT_PADDLE1",
            short_name: "RIGHT_PADDLE1",
            doc: Some(
                "Upper or primary paddle, under your right hand (e.g. Xbox Elite paddle P1, DualSense Edge RB button, Right Joy-Con SR button, Steam Controller R4 button)\n",
            ),
            available_since: None,
        },
        GroupValue {
            name: "SDL_GAMEPAD_BUTTON_LEFT_PADDLE1",
            short_name: "LEFT_PADDLE1",
            doc: Some(
                "Upper or primary paddle, under your left hand (e.g. Xbox Elite paddle P3, DualSense Edge LB button, Left Joy-Con SL button, Steam Controller L4 button)\n",
            ),
            available_since: None,
        },
        GroupValue {
            name: "SDL_GAMEPAD_BUTTON_RIGHT_PADDLE2",
            short_name: "RIGHT_PADDLE2",
            doc: Some(
                "Lower or secondary paddle, under your right hand (e.g. Xbox Elite paddle P2, DualSense Edge right Fn button, Right Joy-Con SL button, Steam Controller R5 button)\n",
            ),
            available_since: None,
        },
        GroupValue {
            name: "SDL_GAMEPAD_BUTTON_LEFT_PADDLE2",
            short_name: "LEFT_PADDLE2",
            doc: Some(
                "Lower or secondary paddle, under your left hand (e.g. Xbox Elite paddle P4, DualSense Edge left Fn button, Left Joy-Con SR button, Steam Controller L5 button)\n",
            ),
            available_since: None,
        },
        GroupValue {
            name: "SDL_GAMEPAD_BUTTON_TOUCHPAD",
            short_name: "TOUCHPAD",
            doc: Some("PS4/PS5 touchpad button\n"),
            available_since: None,
        },
        GroupValue {
            name: "SDL_GAMEPAD_BUTTON_MISC2",
            short_name: "MISC2",
            doc: Some("Additional button\n"),
            available_since: None,
        },
        GroupValue {
            name: "SDL_GAMEPAD_BUTTON_MISC3",
            short_name: "MISC3",
            doc: Some("Additional button (e.g. Nintendo GameCube left trigger click)\n"),
            available_since: None,
        },
        GroupValue {
            name: "SDL_GAMEPAD_BUTTON_MISC4",
            short_name: "MISC4",
            doc: Some("Additional button (e.g. Nintendo GameCube right trigger click)\n"),
            available_since: None,
        },
        GroupValue {
            name: "SDL_GAMEPAD_BUTTON_MISC5",
            short_name: "MISC5",
            doc: Some("Additional button\n"),
            available_since: None,
        },
        GroupValue {
            name: "SDL_GAMEPAD_BUTTON_MISC6",
            short_name: "MISC6",
            doc: Some("Additional button\n"),
            available_since: None,
        },
        GroupValue {
            name: "SDL_GAMEPAD_BUTTON_COUNT",
            short_name: "COUNT",
            doc: None,
            available_since: None,
        },
    ],
};
pub const METADATA_SDL_GamepadButtonLabel: Group = Group {
    module: "gamepad",
    kind: GroupKind::Enum,
    name: "SDL_GamepadButtonLabel",
    short_name: "GamepadButtonLabel",
    doc: Some(
        "The set of gamepad button labels\n\nThis isn't a complete set, just the face buttons to make it easy to show\nbutton prompts.\n\nFor a complete set, you should look at the button and gamepad type and have\na set of symbols that work well with your art style.\n\n## Availability\nThis enum is available since SDL 3.2.0.\n",
    ),
    available_since: Some(SDL_VERSIONNUM(3, 2, 0)),
    values: &[
        GroupValue {
            name: "SDL_GAMEPAD_BUTTON_LABEL_UNKNOWN",
            short_name: "UNKNOWN",
            doc: None,
            available_since: None,
        },
        GroupValue {
            name: "SDL_GAMEPAD_BUTTON_LABEL_A",
            short_name: "A",
            doc: None,
            available_since: None,
        },
        GroupValue {
            name: "SDL_GAMEPAD_BUTTON_LABEL_B",
            short_name: "B",
            doc: None,
            available_since: None,
        },
        GroupValue {
            name: "SDL_GAMEPAD_BUTTON_LABEL_X",
            short_name: "X",
            doc: None,
            available_since: None,
        },
        GroupValue {
            name: "SDL_GAMEPAD_BUTTON_LABEL_Y",
            short_name: "Y",
            doc: None,
            available_since: None,
        },
        GroupValue {
            name: "SDL_GAMEPAD_BUTTON_LABEL_CROSS",
            short_name: "CROSS",
            doc: None,
            available_since: None,
        },
        GroupValue {
            name: "SDL_GAMEPAD_BUTTON_LABEL_CIRCLE",
            short_name: "CIRCLE",
            doc: None,
            available_since: None,
        },
        GroupValue {
            name: "SDL_GAMEPAD_BUTTON_LABEL_SQUARE",
            short_name: "SQUARE",
            doc: None,
            available_since: None,
        },
        GroupValue {
            name: "SDL_GAMEPAD_BUTTON_LABEL_TRIANGLE",
            short_name: "TRIANGLE",
            doc: None,
            available_since: None,
        },
    ],
};
pub const METADATA_SDL_GamepadAxis: Group = Group {
    module: "gamepad",
    kind: GroupKind::Enum,
    name: "SDL_GamepadAxis",
    short_name: "GamepadAxis",
    doc: Some(
        "The list of axes available on a gamepad\n\nThumbstick axis values range from [`SDL_JOYSTICK_AXIS_MIN`] to\n[`SDL_JOYSTICK_AXIS_MAX`], and are centered within ~8000 of zero, though\nadvanced UI will allow users to set or autodetect the dead zone, which\nvaries between gamepads.\n\nTrigger axis values range from 0 (released) to [`SDL_JOYSTICK_AXIS_MAX`] (fully\npressed) when reported by [`SDL_GetGamepadAxis()`]. Note that this is not the\nsame range that will be reported by the lower-level [`SDL_GetJoystickAxis()`].\n\n## Availability\nThis enum is available since SDL 3.2.0.\n",
    ),
    available_since: Some(SDL_VERSIONNUM(3, 2, 0)),
    values: &[
        GroupValue {
            name: "SDL_GAMEPAD_AXIS_INVALID",
            short_name: "INVALID",
            doc: None,
            available_since: None,
        },
        GroupValue {
            name: "SDL_GAMEPAD_AXIS_LEFTX",
            short_name: "LEFTX",
            doc: None,
            available_since: None,
        },
        GroupValue {
            name: "SDL_GAMEPAD_AXIS_LEFTY",
            short_name: "LEFTY",
            doc: None,
            available_since: None,
        },
        GroupValue {
            name: "SDL_GAMEPAD_AXIS_RIGHTX",
            short_name: "RIGHTX",
            doc: None,
            available_since: None,
        },
        GroupValue {
            name: "SDL_GAMEPAD_AXIS_RIGHTY",
            short_name: "RIGHTY",
            doc: None,
            available_since: None,
        },
        GroupValue {
            name: "SDL_GAMEPAD_AXIS_LEFT_TRIGGER",
            short_name: "LEFT_TRIGGER",
            doc: None,
            available_since: None,
        },
        GroupValue {
            name: "SDL_GAMEPAD_AXIS_RIGHT_TRIGGER",
            short_name: "RIGHT_TRIGGER",
            doc: None,
            available_since: None,
        },
        GroupValue {
            name: "SDL_GAMEPAD_AXIS_COUNT",
            short_name: "COUNT",
            doc: None,
            available_since: None,
        },
    ],
};
pub const METADATA_SDL_GamepadCapSenseType: Group = Group {
    module: "gamepad",
    kind: GroupKind::Enum,
    name: "SDL_GamepadCapSenseType",
    short_name: "GamepadCapSenseType",
    doc: Some(
        "The list of capsense types on a gamepad\n\n## Availability\nThis enum is available since SDL 3.6.0.\n\n## See also\n- [`SDL_GamepadHasCapSense`]\n- [`SDL_GetGamepadCapSense`]\n",
    ),
    available_since: Some(SDL_VERSIONNUM(3, 6, 0)),
    values: &[
        GroupValue {
            name: "SDL_GAMEPAD_CAPSENSE_INVALID",
            short_name: "INVALID",
            doc: None,
            available_since: None,
        },
        GroupValue {
            name: "SDL_GAMEPAD_CAPSENSE_LEFT_STICK",
            short_name: "LEFT_STICK",
            doc: Some("Activated by touching the top of the left thumbstick\n"),
            available_since: None,
        },
        GroupValue {
            name: "SDL_GAMEPAD_CAPSENSE_RIGHT_STICK",
            short_name: "RIGHT_STICK",
            doc: Some("Activated by touching the top of the right thumbstick\n"),
            available_since: None,
        },
        GroupValue {
            name: "SDL_GAMEPAD_CAPSENSE_LEFT_GRIP",
            short_name: "LEFT_GRIP",
            doc: Some("Activated by gripping the left handle of the controller\n"),
            available_since: None,
        },
        GroupValue {
            name: "SDL_GAMEPAD_CAPSENSE_RIGHT_GRIP",
            short_name: "RIGHT_GRIP",
            doc: Some("Activated by gripping the right handle of the controller\n"),
            available_since: None,
        },
        GroupValue {
            name: "SDL_GAMEPAD_CAPSENSE_COUNT",
            short_name: "COUNT",
            doc: None,
            available_since: None,
        },
    ],
};
pub const METADATA_SDL_GamepadBindingType: Group = Group {
    module: "gamepad",
    kind: GroupKind::Enum,
    name: "SDL_GamepadBindingType",
    short_name: "GamepadBindingType",
    doc: Some(
        "Types of gamepad control bindings.\n\nA gamepad is a collection of bindings that map arbitrary joystick buttons,\naxes and hat switches to specific positions on a generic console-style\ngamepad. This enum is used as part of [`SDL_GamepadBinding`] to specify those\nmappings.\n\n## Availability\nThis enum is available since SDL 3.2.0.\n",
    ),
    available_since: Some(SDL_VERSIONNUM(3, 2, 0)),
    values: &[
        GroupValue {
            name: "SDL_GAMEPAD_BINDTYPE_NONE",
            short_name: "NONE",
            doc: None,
            available_since: None,
        },
        GroupValue {
            name: "SDL_GAMEPAD_BINDTYPE_BUTTON",
            short_name: "BUTTON",
            doc: None,
            available_since: None,
        },
        GroupValue {
            name: "SDL_GAMEPAD_BINDTYPE_AXIS",
            short_name: "AXIS",
            doc: None,
            available_since: None,
        },
        GroupValue {
            name: "SDL_GAMEPAD_BINDTYPE_HAT",
            short_name: "HAT",
            doc: None,
            available_since: None,
        },
    ],
};
pub const METADATA_SDL_GamepadBinding__AnonUnion1__AnonStruct1: Struct = Struct {
    module: "gamepad",
    kind: StructKind::Struct,
    name: "SDL_GamepadBinding__AnonUnion1__AnonStruct1",
    doc: None,
    available_since: None,
    fields: &[
        Field {
            name: "axis",
            doc: None,
            available_since: None,
            ty: "::core::ffi::c_int",
        },
        Field {
            name: "axis_min",
            doc: None,
            available_since: None,
            ty: "::core::ffi::c_int",
        },
        Field {
            name: "axis_max",
            doc: None,
            available_since: None,
            ty: "::core::ffi::c_int",
        },
    ],
};
pub const METADATA_SDL_GamepadBinding__AnonUnion1__AnonStruct2: Struct = Struct {
    module: "gamepad",
    kind: StructKind::Struct,
    name: "SDL_GamepadBinding__AnonUnion1__AnonStruct2",
    doc: None,
    available_since: None,
    fields: &[
        Field {
            name: "hat",
            doc: None,
            available_since: None,
            ty: "::core::ffi::c_int",
        },
        Field {
            name: "hat_mask",
            doc: None,
            available_since: None,
            ty: "::core::ffi::c_int",
        },
    ],
};
pub const METADATA_SDL_GamepadBinding__AnonUnion1: Struct = Struct {
    module: "gamepad",
    kind: StructKind::Union,
    name: "SDL_GamepadBinding__AnonUnion1",
    doc: None,
    available_since: None,
    fields: &[
        Field {
            name: "button",
            doc: None,
            available_since: None,
            ty: "::core::ffi::c_int",
        },
        Field {
            name: "axis",
            doc: None,
            available_since: None,
            ty: "SDL_GamepadBinding__AnonUnion1__AnonStruct1",
        },
        Field {
            name: "hat",
            doc: None,
            available_since: None,
            ty: "SDL_GamepadBinding__AnonUnion1__AnonStruct2",
        },
    ],
};
pub const METADATA_SDL_GamepadBinding__AnonUnion2__AnonStruct1: Struct = Struct {
    module: "gamepad",
    kind: StructKind::Struct,
    name: "SDL_GamepadBinding__AnonUnion2__AnonStruct1",
    doc: None,
    available_since: None,
    fields: &[
        Field {
            name: "axis",
            doc: None,
            available_since: None,
            ty: "SDL_GamepadAxis",
        },
        Field {
            name: "axis_min",
            doc: None,
            available_since: None,
            ty: "::core::ffi::c_int",
        },
        Field {
            name: "axis_max",
            doc: None,
            available_since: None,
            ty: "::core::ffi::c_int",
        },
    ],
};
pub const METADATA_SDL_GamepadBinding__AnonUnion2: Struct = Struct {
    module: "gamepad",
    kind: StructKind::Union,
    name: "SDL_GamepadBinding__AnonUnion2",
    doc: None,
    available_since: None,
    fields: &[
        Field {
            name: "button",
            doc: None,
            available_since: None,
            ty: "SDL_GamepadButton",
        },
        Field {
            name: "axis",
            doc: None,
            available_since: None,
            ty: "SDL_GamepadBinding__AnonUnion2__AnonStruct1",
        },
    ],
};
pub const METADATA_SDL_GamepadBinding: Struct = Struct {
    module: "gamepad",
    kind: StructKind::Struct,
    name: "SDL_GamepadBinding",
    doc: Some(
        "A mapping between one joystick input to a gamepad control.\n\nA gamepad has a collection of several bindings, to say, for example, when\njoystick button number 5 is pressed, that should be treated like the\ngamepad's \"start\" button.\n\nSDL has these bindings built-in for many popular controllers, and can add\nmore with a simple text string. Those strings are parsed into a collection\nof these structs to make it easier to operate on the data.\n\n## Availability\nThis struct is available since SDL 3.2.0.\n\n## See also\n- [`SDL_GetGamepadBindings`]\n",
    ),
    available_since: Some(SDL_VERSIONNUM(3, 2, 0)),
    fields: &[
        Field {
            name: "input_type",
            doc: None,
            available_since: None,
            ty: "SDL_GamepadBindingType",
        },
        Field {
            name: "input",
            doc: None,
            available_since: None,
            ty: "SDL_GamepadBinding__AnonUnion1",
        },
        Field {
            name: "output_type",
            doc: None,
            available_since: None,
            ty: "SDL_GamepadBindingType",
        },
        Field {
            name: "output",
            doc: None,
            available_since: None,
            ty: "SDL_GamepadBinding__AnonUnion2",
        },
    ],
};
