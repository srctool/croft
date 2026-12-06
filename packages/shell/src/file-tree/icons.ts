// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

/** The file tree's icons. `folder` is registered with the title bar's. */

import article from "@material-symbols/svg-400/outlined/article.svg?raw";
import code from "@material-symbols/svg-400/outlined/code.svg?raw";
import css from "@material-symbols/svg-400/outlined/css.svg?raw";
import data_object from "@material-symbols/svg-400/outlined/data_object.svg?raw";
import deployed_code from "@material-symbols/svg-400/outlined/deployed_code.svg?raw";
import description from "@material-symbols/svg-400/outlined/description.svg?raw";
import draft from "@material-symbols/svg-400/outlined/draft.svg?raw";
import folder_open from "@material-symbols/svg-400/outlined/folder_open.svg?raw";
import folder_zip from "@material-symbols/svg-400/outlined/folder_zip.svg?raw";
import font_download from "@material-symbols/svg-400/outlined/font_download.svg?raw";
import html from "@material-symbols/svg-400/outlined/html.svg?raw";
import image from "@material-symbols/svg-400/outlined/image.svg?raw";
import javascript from "@material-symbols/svg-400/outlined/javascript.svg?raw";
import license from "@material-symbols/svg-400/outlined/license.svg?raw";
import lock from "@material-symbols/svg-400/outlined/lock.svg?raw";
import movie from "@material-symbols/svg-400/outlined/movie.svg?raw";
import music_note from "@material-symbols/svg-400/outlined/music_note.svg?raw";
import picture_as_pdf from "@material-symbols/svg-400/outlined/picture_as_pdf.svg?raw";
import settings from "@material-symbols/svg-400/outlined/settings.svg?raw";
import table from "@material-symbols/svg-400/outlined/table.svg?raw";
import terminal from "@material-symbols/svg-400/outlined/terminal.svg?raw";
import { registerSvgs } from "../title-bar/icons.ts";

export function registerFileIcons(): void {
  registerSvgs({
    article,
    code,
    css,
    data_object,
    deployed_code,
    description,
    draft,
    folder_open,
    folder_zip,
    font_download,
    html,
    image,
    javascript,
    license,
    lock,
    movie,
    music_note,
    picture_as_pdf,
    settings,
    table,
    terminal,
  });
}
