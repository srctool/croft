// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

type ContextArea = HTMLElement & { open: boolean; show(x: number, y: number): Promise<void> };

/**
 * WebKit asks for a context menu when the button goes down, and the release then dismisses the
 * menu it just opened (a `camo-context-menu-area` bug). Open it again if the release closed it.
 * A new press or key means the user closed it, perhaps by choosing an entry: leave it closed, or
 * the menu comes back over whatever they do next.
 */
export function keepMenuOpen(event: PointerEvent): void {
  if (event.button !== 2 && !(event.button === 0 && event.ctrlKey)) return;
  const area = event.currentTarget as ContextArea;
  const { clientX, clientY } = event;
  const acted = new AbortController();
  // After the `toggle` event that tells the menu it closed.
  const timer = setTimeout(() => {
    acted.abort();
    if (!area.open) void area.show(clientX, clientY);
  }, 50);
  const stop = (): void => {
    clearTimeout(timer);
    acted.abort();
  };
  const options = { capture: true, signal: acted.signal };
  window.addEventListener("pointerdown", stop, options);
  window.addEventListener("keydown", stop, options);
}
