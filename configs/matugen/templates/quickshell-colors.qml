pragma Singleton
import QtQuick

QtObject {
    readonly property color bg: "{{colors.surface.default.hex}}"
    readonly property color bg2: "{{colors.surface_container.default.hex}}"
    readonly property color fg: "{{colors.on_surface.default.hex}}"
    readonly property color fgDim: "{{colors.on_surface_variant.default.hex}}"
    readonly property color brd: "{{colors.outline_variant.default.hex}}"
    readonly property color accent: "{{colors.primary.default.hex}}"
    readonly property color accentFg: "{{colors.on_primary.default.hex}}"
    readonly property color fill: "{{colors.surface_variant.default.hex}}"
}
