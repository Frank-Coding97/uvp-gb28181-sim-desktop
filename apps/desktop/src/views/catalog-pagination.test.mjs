import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import test from "node:test";
import ts from "typescript";

const view = await readFile(new URL("./Settings.vue", import.meta.url), "utf8");
const backend = await readFile(new URL("../../src-tauri/src/lib.rs", import.meta.url), "utf8");
const validateBody = view.match(/function validateDraft\(\): string \| null \{([\s\S]*?)\n\}/)?.[1];
assert.ok(validateBody);
const validate = new Function("deviceDraft", "networkDraft", "activeKey", ts.transpile(`
  function validateDraft(): string | null { ${validateBody} }
  return validateDraft();
`));
const device = {
  device_id: "34020000001310000001", register_expires_secs: 3600,
  heartbeat_interval_secs: 60, heartbeat_fail_threshold: 3, hardware_version: "",
};

test("目录分页输入只接受自动或 1～10000 的整数", () => {
  for (const limit of [null, 1, 5, 10000]) {
    assert.equal(validate({ value: { ...device, catalog_page_size: limit } },
      { value: { bind_mode: "auto" } }, { value: "device" }), null);
  }
  for (const limit of [0, -1, 1.5, 10001, "", "5", undefined, NaN, Infinity]) {
    assert.match(validate({ value: { ...device, catalog_page_size: limit } },
      { value: { bind_mode: "auto" } }, { value: "device" }) ?? "", /目录.*1.*10000/);
  }
});

test("目录分页提供模式、条数和真实行为说明并遵循运行锁定", () => {
  assert.doesNotMatch(view, /目录分页（后续阶段）/);
  assert.match(view, /v-model="catalogPaginationMode"[^>]*:disabled="locked"/);
  assert.match(view, /v-model.number="deviceDraft.catalog_page_size"[^>]*min="1"[^>]*max="10000"[^>]*:disabled="locked"/);
  assert.match(view, /条数为上限，报文较大时可能提前分包/);
  assert.match(view, /left.catalog_page_size === right.catalog_page_size/);
  assert.match(backend, /catalog_page_size: resolved.device.catalog_page_size/);
});
