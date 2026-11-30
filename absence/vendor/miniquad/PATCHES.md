# ABSENCE Wayland HiDPI patch

Base: crates.io `miniquad` **0.4.11**, vendored as source and selected by the root `[patch.crates-io]`. Original MIT/Apache licenses are retained. No compiled artifact is vendored. Updating Miniquad must explicitly review/remove this patch; changing a global Cargo registry cache is not part of the fix.

Changes:

- Bind `wp_fractional_scale_manager_v1` and a per-surface `wp_viewport` when HiDPI is enabled and both protocols are available. Preferred scale is in units of 1/120. Render buffers round surface-local dimensions times that scale; buffer scale stays one, viewport destination stays logical.
- Keep logical dimensions independent of the EGL framebuffer. DPI-only events resize EGL and emit resize/pointer events even without an xdg configure. `window::logical_size()` exposes exact Wayland dimensions, including odd sizes whose rounded pixels cannot be divided back exactly.
- Fall back to the maximum integer scale of outputs actually entered by the surface. Other monitors' announcements cannot overwrite the active surface's DPI.
- Correct pointer enter coordinates and retain surface-local pointer position across DPI changes. Touch already converts through the same DPI value.
- Handle window-size requests, zero-sized configure suggestions, client decoration margins and windowed/fullscreen restore without integer casts of fractional scales.
- Use startup roundtrips rather than blocking on an unspecified count of events before the first buffer is mapped.
- Correct viewporter interface version (1) and complete constructor argument-type tables using the dynamically loaded core surface interface.
- Restrict an Android-only helper to Android and scope an existing X11 clipboard static-reference lint allowance to its event-loop function. Neither changes Linux Wayland behavior.

The included `fractional-scale-v1.xml` is the installed upstream Wayland protocol specification, with its complete MIT copyright/license. The implementation follows its buffer rounding and viewport requirements. Linux X11 fallback and other graphics backends are otherwise retained.

Validation is described in the application's `docs/HIDPI.md`: a real 150% Hyprland display, isolated compositor tests at 100/125/150/200%, actual mouse clicks, live mode/scale changes and exact framebuffer/logical-size assertions. Vendored source formatting is checked separately with rustfmt (edition 2018, `skip_children=true`) for modified files.
