# Design

## Direction

- The Ayu palette, with the same values as Nexus vlv. Dark, light, or the theme of macOS.
- Amber marks what you can act on. The ring is green, amber from 10 seconds and red from 5.
- System font; codes use the monospaced one, so they never shift.
- Tokens live in `src/app.css`. Components never use raw colors, except the brand color of each badge.

## Accessibility

- The ring always shows the seconds as a number, never color alone.
- Icon-only buttons have a tooltip and a label. Everything works with the keyboard, reordering included.
- Animations stop with *Reduce motion*.

## Icon

A hardware token: its screen shows the digits of a code on three tiles, and the bar under it is the time left. The tile, the amber and the three colors are those of the other vlv apps. At 16 and 32 px the digits are left out. The menu bar icon is the same token in one color.

Sources: `Support/AppIcon.svg`, `Support/AppIconSmall.svg` (16 and 32 px) and `Support/TrayIcon.svg`. `scripts/generate-app-icon.py` renders the rest.
