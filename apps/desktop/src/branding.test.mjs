import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { mkdtemp, readFile, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import test from "node:test";

const root = new URL("../../../", import.meta.url);
const read = (path) => readFile(new URL(path, root), "utf8");
const config = JSON.parse(await read("apps/desktop/src-tauri/tauri.conf.json"));
const name = "UVP GB28181 Sim Desktop";

test("应用、窗口和页面使用模拟器完整名称，沿用原数据与升级身份", async () => {
  assert.equal(config.productName, name);
  assert.equal(config.app.windows[0].title, name);
  assert.equal(config.identifier, "com.uvp.gb28181.desktop");
  assert.match(await read("apps/desktop/index.html"), /<title>UVP GB28181 Sim Desktop<\/title>/);
  for (const path of ["apps/desktop/src/App.vue", "apps/desktop/src/views/Settings.vue"]) {
    assert.match(await read(path), /__APP_NAME__/);
  }
  assert.match(await read("apps/desktop/src/views/Settings.vue"), /\{\{ appName \}\}/);
  assert.match(await read("apps/desktop/vite.config.ts"), /__APP_NAME__: JSON.stringify\(tauriConf.productName\)/);
});

test("侧栏使用紧凑品牌标题，完整名称保留悬停提示", async () => {
  const app = await read("apps/desktop/src/App.vue");
  assert.match(app, /class="brand" :title="appName"/);
  assert.match(app, /class="brand-title">GB28181 Sim<\/div>/);
  assert.match(app, /class="brand-sub">桌面端模拟器 · 压测<\/div>/);
  assert.match(app, /\.brand-title\s*\{[^}]*white-space: nowrap/);
});

test("macOS 应用目录、卷名和归档名称均取自产品名", async () => {
  const script = await read("apps/desktop/build-macos-dmg.sh");
  assert.match(script, /PRODUCT_NAME=.*tauri.conf.json.*productName/);
  assert.match(script, /APP_DIR=.*\$\{PRODUCT_NAME\}\.app/);
  assert.match(script, /-volname "\$PRODUCT_NAME"/);
  assert.match(script, /DMG=.*\$\{ARTIFACT_NAME\}/);
  assert.match(script, /UPDATER_ARCHIVE=.*\$\{ARTIFACT_NAME\}/);
});

test("更新清单生成的新包名与产品名一致，并编码空格", async () => {
  const dir = await mkdtemp(join(tmpdir(), "uvp-branding-"));
  try {
    const macName = `${name.replaceAll(" ", "-")}_${config.version}_aarch64.app.tar.gz`;
    const winName = `${name}_${config.version}_x64-setup.exe`;
    await writeFile(join(dir, `${macName}.sig`), "test-macos-signature");
    await writeFile(join(dir, `${winName}.sig`), "test-windows-signature");
    const output = execFileSync(process.execPath, [
      new URL("scripts/publish-update-manifest.mjs", root).pathname,
      "--sig-dir", dir, "--site-dir", join(dir, "site"), "--notes", "branding test",
      "--dry-run", "--no-check",
    ], { encoding: "utf8" });
    assert.ok(output.includes(encodeURIComponent(macName)));
    assert.ok(output.includes(encodeURIComponent(winName)));
    assert.ok(output.includes("test-macos-signature"));
    assert.ok(output.includes("test-windows-signature"));
  } finally {
    await rm(dir, { recursive: true, force: true });
  }
});

test("Windows 改名迁移沿用旧卸载器并保留用户数据", async () => {
  assert.equal(config.bundle.windows?.nsis?.installerHooks, "./windows/rename-product.nsh");
  const hook = await read("apps/desktop/src-tauri/windows/rename-product.nsh");
  assert.match(hook, /UVP GB28181 Desktop/);
  assert.match(hook, /NSIS_HOOK_PREINSTALL/);
  assert.match(hook, /NSIS_HOOK_POSTINSTALL/);
  assert.match(hook, /\/S \/P \/UPDATE/);
  assert.match(hook, /IsShortcutTarget/);
  assert.doesNotMatch(hook, /(?:RMDir|RmDir)\s+\/r|\$APPDATA|\$LOCALAPPDATA/);
});
