// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

/**
 * The shell's side of `croft-core::api` (L2-4b): what the plugin API tells sprouts (events from
 * other sprouts, changed settings, a cancelled job) and the jobs the status bar shows. Typed
 * commands and two events in the app; nothing in a browser, where the fake core has no router.
 */

export interface ApiNotice {
  readonly field: string;
  readonly sprout: string;
  readonly method: string;
  readonly params: unknown;
  /** The sprout that published an event; its own views already have it. */
  readonly from: string | null;
}

export interface RunningJob {
  readonly token: string;
  readonly sprout: string;
  readonly title: string;
  readonly cancellable: boolean;
  /** 0 to 1; `null` when the length is unknown. */
  readonly fraction: number | null;
}

export interface Api {
  running(): Promise<RunningJob[]>;
  /** Calls the handlers for what happens from now on. */
  watch(onNotice: (notice: ApiNotice) => void, onJobs: () => void): Promise<void>;
  cancel(token: string): Promise<void>;
}

const bindings = () => import("./bindings.ts");

export const appApi: Api = {
  running: async () => (await bindings()).commands.jobsRunning(),
  watch: async (onNotice, onJobs) => {
    const { events } = await bindings();
    await events.apiNotice.listen(({ payload }) => {
      let params: unknown = null;
      try {
        params = JSON.parse(payload.params);
      } catch {
        // The core sends JSON it wrote itself; an unreadable one reaches the view as null.
      }
      onNotice({ ...payload, params });
    });
    await events.jobsChanged.listen(() => onJobs());
  },
  cancel: async (token) => {
    await (await bindings()).commands.jobsCancel(token);
  },
};

/** In a browser there is no router, so there is nothing to hear. */
export const noApi: Api = {
  running: async () => [],
  watch: async () => {},
  cancel: async () => {},
};
