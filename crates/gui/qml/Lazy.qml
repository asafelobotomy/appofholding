import QtQuick

// A dialog, menu or page that is built the first time it is wanted, so opening the window doesn't
// wait for it: `Lazy { id: about; AboutDialog {} }`, then `about.get().open()`.
Loader {
    id: lazy
    default property alias wanted: lazy.sourceComponent
    // Built and open right now.
    readonly property bool showing: item !== null && item.visible
    active: false
    function get() {
        active = true;
        return item;
    }
}
