// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

import { expect, test } from "vitest";
import type { CommandError, FieldSpecDto } from "../core.ts";
import { createFakeCore, fakeCore } from "./index.ts";

const spec = (name: string): FieldSpecDto => ({
  name,
  icon: "folder",
  color: "blue",
  purpose: "",
  mode: "project",
  look: {
    skin: "material",
    density: "compact",
    theme: "one-dark",
    keymap: "default",
    accent: "",
    font: "",
  },
});

test("NFR-9 the fake core answers the same typed commands as the app", async () => {
  expect((await fakeCore.appInfo()).name).toBe("Croft");
  await expect(fakeCore.shellReady()).resolves.toBeUndefined();
});

test("FR-7 create, switch and delete a field", async () => {
  const core = createFakeCore();
  const a = await core.fieldsCreate(spec("Software"));
  await core.fieldsCreate(spec("Streaming"));
  expect(a.id).toBe("software");
  expect(await core.windowField()).toBeNull();
  await core.windowSwitchField("software");
  expect((await core.windowField())?.id).toBe("software");
  await core.windowSwitchField("streaming");
  await core.fieldsDelete("software");
  expect((await core.fieldsList()).map((f) => f.id)).toEqual(["streaming"]);
  await expect(core.fieldsDelete("streaming")).rejects.toMatchObject({
    code: "croft-fields-delete-inUse",
  } satisfies Partial<CommandError>);
});

test("FR-7 New Window with Field opens a second window and marks the field", async () => {
  const core = createFakeCore();
  await core.fieldsCreate(spec("Software"));
  await core.windowSwitchField("software");
  const second = await core.windowNewWithField("software");
  expect(second).not.toBe("main");
  const [field] = await core.fieldsList();
  expect(field?.open_in).toEqual(["main", second].sort());
});

test("FR-7 ids stay unique and bad values are refused with the core's codes", async () => {
  const core = createFakeCore();
  const ids = [
    (await core.fieldsCreate(spec("My field"))).id,
    (await core.fieldsCreate(spec("My field"))).id,
  ];
  expect(ids).toEqual(["my-field", "my-field-2"]);
  await expect(core.fieldsCreate({ ...spec("X"), icon: "nope" })).rejects.toMatchObject({
    code: "croft-fields-validate-invalid",
  });
  await expect(core.fieldsEdit("my-field", { name: "  " })).rejects.toMatchObject({
    code: "croft-fields-validate-invalid",
  });
  await expect(core.windowSwitchField("missing")).rejects.toMatchObject({
    code: "croft-fields-get-notFound",
  });
});

test("FR-7 duplicate copies the setup under a new name", async () => {
  const core = createFakeCore();
  await core.fieldsCreate({ ...spec("Software"), color: "green" });
  const copy = await core.fieldsDuplicate("software", "Software (copy)");
  expect(copy.id).toBe("software-copy");
  expect(copy.spec.color).toBe("green");
  expect(copy.open_in).toEqual([]);
});

test("FR-7 a field has a mode: project by default, general when set, nothing else", async () => {
  const core = createFakeCore();
  const made = await core.fieldsCreate(spec("Files"));
  expect(made.spec.mode).toBe("project");
  const edited = await core.fieldsEdit(made.id, { mode: "general" });
  expect(edited.spec.mode).toBe("general");
  await expect(core.fieldsEdit(made.id, { mode: "remote" })).rejects.toMatchObject({
    code: "croft-fields-validate-invalid",
  });
  expect((await core.fieldsList())[0]?.spec.mode).toBe("general");
});
