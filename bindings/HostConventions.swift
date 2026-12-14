// Generated from nsh-longbridge's host conventions (`bindings/host-conventions.json`, `docs/tokens.md` "Host conventions"). Do not edit.

/// The host conventions' token names.
public enum HostConventionToken {
    public static let menuItemIconVisible = "menu-item-icon-visible"
    public static let menuGroupSeparatorVisible = "menu-group-separator-visible"
    public static let menuShortcutVisible = "menu-shortcut-visible"
    public static let linkCursor = "link-cursor"
    public static let linkHoverUnderline = "link-hover-underline"
    public static let accordionTriggerHoverUnderline = "accordion-trigger-hover-underline"
}

/// A switch's values.
public enum HostSwitch: Int {
    case off = 0
    case on = 1
}
