import QtQuick
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

// One setting's controls. When the setting isn't at its default the line is marked the way uQ
// Settings marks it, with a button that puts the default back (UqChangedMark).
RowLayout {
    id: line
    /// What the setting is now, and what it starts as (undefined: not known yet, not marked).
    property var value
    property var standard
    /// The default in words, for the button's tip.
    property string defaultText: ""
    property string settingName: ""
    default property alias content: body.data
    signal putBack()

    Layout.fillWidth: true
    spacing: Kirigami.Units.smallSpacing

    RowLayout {
        id: body
        Layout.fillWidth: true
        spacing: Kirigami.Units.largeSpacing
    }
    UqChangedMark {
        on: applicationWindow().highlightChanged
        changed: line.standard !== undefined && line.value !== undefined && line.value !== line.standard
        defaultText: line.defaultText
        settingName: line.settingName
        accent: Kirigami.Theme.highlightColor
        radius: Kirigami.Units.cornerRadius
        overhang: Kirigami.Units.smallSpacing
        onPutBack: line.putBack()
    }
}
