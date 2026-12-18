// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

/** The Material Symbols the title bar and fields use (ADR-37); only these are bundled. */

import add from "@material-symbols/svg-400/outlined/add.svg?raw";
import brush from "@material-symbols/svg-400/outlined/brush.svg?raw";
import close from "@material-symbols/svg-400/outlined/close.svg?raw";
import code from "@material-symbols/svg-400/outlined/code.svg?raw";
import crop_square from "@material-symbols/svg-400/outlined/crop_square.svg?raw";
import edit_note from "@material-symbols/svg-400/outlined/edit_note.svg?raw";
import folder from "@material-symbols/svg-400/outlined/folder.svg?raw";
import home from "@material-symbols/svg-400/outlined/home.svg?raw";
import keyboard_arrow_down from "@material-symbols/svg-400/outlined/keyboard_arrow_down.svg?raw";
import left_panel_close from "@material-symbols/svg-400/outlined/left_panel_close.svg?raw";
import left_panel_open from "@material-symbols/svg-400/outlined/left_panel_open.svg?raw";
import minimize from "@material-symbols/svg-400/outlined/minimize.svg?raw";
import movie from "@material-symbols/svg-400/outlined/movie.svg?raw";
import music_note from "@material-symbols/svg-400/outlined/music_note.svg?raw";
import notifications from "@material-symbols/svg-400/outlined/notifications.svg?raw";
import palette from "@material-symbols/svg-400/outlined/palette.svg?raw";
import photo_camera from "@material-symbols/svg-400/outlined/photo_camera.svg?raw";
import podcasts from "@material-symbols/svg-400/outlined/podcasts.svg?raw";
import rocket_launch from "@material-symbols/svg-400/outlined/rocket_launch.svg?raw";
import school from "@material-symbols/svg-400/outlined/school.svg?raw";
import science from "@material-symbols/svg-400/outlined/science.svg?raw";
import spa from "@material-symbols/svg-400/outlined/spa.svg?raw";
import sports_esports from "@material-symbols/svg-400/outlined/sports_esports.svg?raw";
import terminal from "@material-symbols/svg-400/outlined/terminal.svg?raw";
import work from "@material-symbols/svg-400/outlined/work.svg?raw";
import { registerIcons } from "@srctool/camouflage-core";

/** Field icons, in the order `croft_core::fields::ICONS` lists them. */
export const FIELD_ICONS = [
  "folder",
  "code",
  "terminal",
  "edit_note",
  "brush",
  "palette",
  "movie",
  "photo_camera",
  "podcasts",
  "music_note",
  "sports_esports",
  "science",
  "school",
  "work",
  "home",
  "rocket_launch",
] as const;

const sources: Record<string, string> = {
  folder,
  code,
  terminal,
  edit_note,
  brush,
  palette,
  movie,
  photo_camera,
  podcasts,
  music_note,
  sports_esports,
  science,
  school,
  work,
  home,
  rocket_launch,
  add,
  keyboard_arrow_down,
  left_panel_close,
  left_panel_open,
  spa,
  minimize,
  crop_square,
  close,
  notifications,
};

export function registerTitleBarIcons(): void {
  registerSvgs(sources);
}

/** Registers Material Symbols files under their names. */
export function registerSvgs(files: Readonly<Record<string, string>>): void {
  registerIcons(
    Object.fromEntries(
      Object.entries(files).map(([name, source]) => [
        name,
        {
          svg: source.slice(source.indexOf(">") + 1, source.lastIndexOf("</svg>")),
          viewBox: /viewBox="([^"]+)"/.exec(source)?.[1] ?? "0 -960 960 960",
        },
      ]),
    ),
  );
}
