// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

/**
 * Croft's shell UI: Lit 3 on Camouflage Web's Material skin (ADR-3, ADR-37).
 * L1-1 only proves the toolchain: one component renders and the shell tells the core it is ready.
 */

import "@srctool/camouflage-core/define";
import "@srctool/camouflage-skin-material/register";
import { html, LitElement } from "lit";
import { customElement, state } from "lit/decorators.js";
import { getCore } from "./core.ts";

@customElement("croft-app")
export class CroftApp extends LitElement {
  @state() private version = "";

  override async connectedCallback(): Promise<void> {
    super.connectedCallback();
    const core = getCore();
    this.version = (await core.appInfo()).version;
    await this.updateComplete;
    // Smoke tests wait for this, so only say it when a Camouflage component really drew itself
    // in this webview (the open Camouflage check on WebView2 and WebKitGTK, Overview > Risks).
    if (await this.camoRendered()) await core.shellReady();
    else console.error("croft: a Camouflage component did not render");
  }

  private async camoRendered(): Promise<boolean> {
    const button = this.renderRoot.querySelector("camo-button") as HTMLElement | null;
    if (!button || !customElements.get("camo-button")) return false;
    await customElements.whenDefined("camo-button");
<<<<<<< HEAD
    // No requestAnimationFrame here: it never fires in an occluded window, and
    // getBoundingClientRect forces the layout it needs.
    await (button as HTMLElement & { updateComplete?: Promise<unknown> }).updateComplete;
=======
    await new Promise((resolve) => requestAnimationFrame(resolve));
>>>>>>> origin/main
    const box = button.getBoundingClientRect();
    return box.width > 0 && box.height > 0;
  }

  override render() {
    return html`<camo-provider skin="material">
      <camo-button text="Croft ${this.version}"></camo-button>
    </camo-provider>`;
  }
}
