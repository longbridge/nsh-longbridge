// The website's constants: where it lives and what it links to.

import library from '../../../package.json';

/** The site's base path (`/nsh-longbridge/`), always ending in a slash. */
export const BASE = import.meta.env.BASE_URL.endsWith('/') ? import.meta.env.BASE_URL : `${import.meta.env.BASE_URL}/`;

export const SITE_TITLE = 'NSH Longbridge';
export const SITE_DESCRIPTION =
  'Components and design tokens for NSH apps, in TSX or Rust. One theme file restyles every one of them.';
export const REPOSITORY = 'https://github.com/longbridge/nsh-longbridge';
export const NSH_SITE = 'https://nsh.dev';
export const INSTALL = 'nsh add github:longbridge/nsh-longbridge';
/** The command that gives a coding agent the library's skill. */
export const SKILL_INSTALL = 'npx skills add longbridge/nsh-longbridge';
/** The library's release tag at the version this build is of (`v0.1.0`), which `nsh add` and npm take it by. */
export const RELEASE = `v${library.version}`;
/** The command that gives Claude Code the library's MCP server at the release (the Agent skill page has the other
 * clients'). */
export const MCP_INSTALL = `claude mcp add nsh-longbridge -- npx -y github:longbridge/nsh-longbridge#${RELEASE}`;

/** A page of the gallery (`button`), or the site's root for `''`. */
export const href = (id = '') => `${BASE}${id}`;
