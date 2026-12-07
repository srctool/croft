// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

/**
 * Toasts at the bottom right (FR-9), one at a time. Dismissing one, or letting it leave, keeps it
 * in the notification center. The time stands still while it is hovered or focused.
 */

import { css, html, LitElement, nothing, type PropertyValues } from "lit";
import { customElement, state } from "lit/decorators.js";
import type { Notice } from "../notices.ts";

const STAYS_MS = 6000;

@customElement("croft-toasts")
export class CroftToasts extends LitElement {
  static override styles = css`
    /* The skin centers a snackbar; Croft's toasts sit above the status bar, at the right. */
    camo-snackbar {
      position: fixed !important;
      inset: auto 12px 30px auto !important;
      margin: 0 !important;
      translate: none !important;
      transform: none !important;
      width: min(360px, calc(100vw - 24px));
      --camo-snackbar-margin: 0px;
    }
  `;

  @state() private queue: readonly Notice[] = [];
  private timer: ReturnType<typeof setTimeout> | undefined;
  private shownId: number | null = null;

  show(notice: Notice): void {
    this.queue = [...this.queue, notice];
  }

  private next(): void {
    this.queue = this.queue.slice(1);
  }

  override updated(_changed: PropertyValues): void {
    const current = this.queue[0];
    if (current?.id === this.shownId) return;
    this.shownId = current?.id ?? null;
    this.arm();
  }

  override disconnectedCallback(): void {
    clearTimeout(this.timer);
    super.disconnectedCallback();
  }

  private hold(): void {
    clearTimeout(this.timer);
  }

  private arm(): void {
    clearTimeout(this.timer);
    const current = this.queue[0];
    if (current && current.loudness !== "sticky") {
      this.timer = setTimeout(() => this.next(), STAYS_MS);
    }
  }

  override render() {
    const notice = this.queue[0];
    if (!notice) return nothing;
    return html`<camo-snackbar
      message=${notice.title ? `${notice.title}: ${notice.message}` : notice.message}
      tone=${notice.level}
      with-dismiss
      @camo-dismiss=${() => this.next()}
      @pointerenter=${this.hold}
      @pointerleave=${this.arm}
      @focusin=${this.hold}
      @focusout=${this.arm}
    ></camo-snackbar>`;
  }
}
