// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

/** H18: one run-time request, answered with once, this session, always, or no. */

import { html, LitElement } from "lit";
import { customElement, property } from "lit/decorators.js";
import { type PermissionAnswer, type PermissionAsk, question } from "../permissions.ts";

@customElement("croft-permission-prompt")
export class CroftPermissionPrompt extends LitElement {
  @property({ attribute: false }) ask!: PermissionAsk;

  private answer(answer: PermissionAnswer): void {
    this.dispatchEvent(
      new CustomEvent("croft-permission-answer", { detail: { id: this.ask.id, answer } }),
    );
  }

  private button(answer: PermissionAnswer, text: string) {
    return html`<camo-button
      slot=${answer === "no" ? "dismiss" : "confirm"}
      appearance=${answer === "once" ? "filled" : "ghost"}
      text=${text}
      @click=${() => this.answer(answer)}
    ></camo-button>`;
  }

  override render() {
    const { once_only } = this.ask;
    // Closing the dialog any other way is a no.
    return html`<camo-dialog
      open
      title="Permission"
      message=${question(this.ask)}
      @camo-close=${() => this.answer("no")}
    >
      ${
        once_only
          ? html`<p>${
              this.ask.permission === "fs.copy"
                ? "Croft asks about every copy."
                : "This kind of file can run programs, so Croft asks every time."
            }</p>`
          : ""
      }
      ${this.button("no", "Don’t allow")}
      ${once_only ? "" : this.button("always", "Always for this project")}
      ${once_only ? "" : this.button("session", "For this session")}
      ${this.button("once", "Allow once")}
    </camo-dialog>`;
  }
}
