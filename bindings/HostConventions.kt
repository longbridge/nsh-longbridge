// Generated from nsh-longbridge's host conventions (`bindings/host-conventions.json`, `docs/tokens.md` "Host conventions"). Do not edit.

/** The host conventions' token names. */
object HostConventionToken {
    const val MENU_ITEM_ICON_VISIBLE = "menu-item-icon-visible"
    const val MENU_GROUP_SEPARATOR_VISIBLE = "menu-group-separator-visible"
    const val MENU_SHORTCUT_VISIBLE = "menu-shortcut-visible"
    const val LINK_CURSOR = "link-cursor"
    const val LINK_HOVER_UNDERLINE = "link-hover-underline"
    const val ACCORDION_TRIGGER_HOVER_UNDERLINE = "accordion-trigger-hover-underline"
}

/** A switch's values. */
enum class HostSwitch(val value: Int) {
    Off(0),
    On(1),
}
