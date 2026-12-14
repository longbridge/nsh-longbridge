// Generated from nsh-longbridge's host conventions (`bindings/host-conventions.json`, `docs/tokens.md` "Host conventions"). Do not edit.

/** The host conventions' token names. */
export const HostConventionToken = {
  MenuItemIconVisible: "menu-item-icon-visible",
  MenuGroupSeparatorVisible: "menu-group-separator-visible",
  MenuShortcutVisible: "menu-shortcut-visible",
  LinkCursor: "link-cursor",
  LinkHoverUnderline: "link-hover-underline",
  AccordionTriggerHoverUnderline: "accordion-trigger-hover-underline",
} as const;
export type HostConventionToken =
  (typeof HostConventionToken)[keyof typeof HostConventionToken];

/** A switch's values. */
export const HostSwitch = {
  Off: 0,
  On: 1,
} as const;
export type HostSwitch = (typeof HostSwitch)[keyof typeof HostSwitch];
