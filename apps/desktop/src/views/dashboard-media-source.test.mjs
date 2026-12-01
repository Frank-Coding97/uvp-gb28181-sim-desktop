import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";

const source = await readFile(new URL("./Dashboard.vue", import.meta.url), "utf8");
const mediaModes = source.match(/const mediaModes = \[([\s\S]*?)\] as const;/)?.[1];
const detectMediaMode = source.match(/function detectMediaMode\(source: string\): MediaMode \{([\s\S]*?)\n\}/)?.[1];
const syncLiveSource = source.match(/function syncLiveSource\(\) \{([\s\S]*?)\n\}/)?.[1];
const toggleRegistration = source.match(/async function toggleRegistration\(\) \{([\s\S]*?)\n\}/)?.[1];
const registrationButton = source.match(/<n-button[^>]*@click="toggleRegistration"[^>]*>/s)?.[0];

assert.match(
  source,
  /type MediaMode = "camera" \| "screen" \| "file";/,
  "首页媒体来源类型只应保留摄像头、屏幕和视频文件",
);
assert.ok(mediaModes, "应存在首页媒体来源选项");
assert.doesNotMatch(
  mediaModes,
  /value:\s*"none"|label:\s*"仅信令"/,
  "首页视频采集区不应再展示仅信令模式",
);
assert.match(
  detectMediaMode ?? "",
  /return "camera";/,
  "旧配置没有视频源时应迁移到摄像头模式",
);
assert.ok(toggleRegistration, "应存在首页注册/注销处理函数");
assert.match(
  toggleRegistration,
  /if \(!deviceLive\.value && !mediaSourceReady\.value\) return;/,
  "没有实际视频源时只应拒绝注册，不能阻止已运行设备注销",
);
assert.ok(registrationButton, "应存在首页注册/注销按钮");
// 按钮禁用条件已收敛到 registerBlocker(单一真相),这里改断言其内部判定,
// 语义不变:没有实际视频源只应挡住注册,不影响注销。
const registerBlocker = source.match(/const registerBlocker = computed\(\(\) => \{([\s\S]*?)\n\}\);/)?.[1] ?? "";
assert.match(
  registerBlocker,
  /if \(!mediaSourceReady\.value\) return/,
  "没有实际视频源时应作为注册禁用原因",
);
assert.match(
  registrationButton,
  /!!registerBlocker/,
  "注册按钮禁用必须走统一判定,不能另拼条件",
);
assert.doesNotMatch(
  source,
  /当前仅进行 SIP 信令模拟|不发送媒体流/,
  "首页不应残留仅信令模式提示",
);
assert.ok(syncLiveSource, "应存在首页实时源同步逻辑");
// 音频选择由独立的 selectedAudio 状态保存(初值取自已保存 URI 的 audio=),
// 切换摄像头/屏幕时沿用它,而不是被重置为 none。
assert.match(source, /const selectedAudio = ref<string>\(liveSourceAudio\(form\.value\.video_source\)\)/, "音频选择初值应取自已保存的媒体源");
assert.match(syncLiveSource ?? "", /selectedAudio\.value/, "切换采集设备时应保留音频来源选择");
assert.doesNotMatch(
  syncLiveSource ?? "",
  /audio_codec|width|height|bitrate|video_codec|video_fps|keyframe_interval/,
  "首页实时源 URI 不应覆盖音视频配置页中的固定编码参数",
);

// 内置演示视频是首页默认媒体源：挂载时拉一次路径并落成「视频文件」模式。
// 不能覆盖用户已选来源，也不能在设备运行中改写正在用的媒体源。
const applyBuiltin = source.match(/async function applyBuiltinVideoSource\(\) \{([\s\S]*?)\n\}/)?.[1] ?? "";
const builtinLoader = source.match(/async function loadBuiltinVideoSource\(\): Promise<string \| null> \{([\s\S]*?)\n\}/)?.[1] ?? "";
assert.match(
  source,
  /void applyBuiltinVideoSource\(\);/,
  "首页挂载时应尝试启用内置演示视频",
);
assert.match(builtinLoader, /invoke<string \| null>\("builtin_video_source"\)/, "内置视频路径应取自后端命令");
assert.match(builtinLoader, /builtinVideoSource\.value = source/, "内置视频路径应缓存，避免反复问后端");
assert.match(applyBuiltin, /form\.value\.video_source\.trim\(\)/, "已有媒体源时不应覆盖用户选择");
assert.match(applyBuiltin, /deviceLive\.value/, "设备运行中不应改写媒体源");
assert.match(applyBuiltin, /mediaMode\.value = "file"/, "填入内置视频后应切到视频文件模式");

// 回归：点「视频文件」选项卡不能再弹文件选择框。
// 之前 setMediaMode("file") 无条件 await pickVideoFile()，导致切到摄像头/屏幕
// 再切回来时明明有内置素材，却强制用户重新选一遍文件。
const setMediaMode = source.match(/async function setMediaMode\(mode: MediaMode\) \{([\s\S]*?)\n\}/)?.[1] ?? "";
assert.ok(setMediaMode, "应存在首页媒体来源切换处理函数");
assert.doesNotMatch(setMediaMode, /pickVideoFile/, "切换选项卡不应弹出文件选择框");
assert.match(setMediaMode, /lastFileSource\.value/, "切回视频文件应复用上次的文件");
assert.match(setMediaMode, /loadBuiltinVideoSource\(\)/, "没有历史文件时应回落到内置演示素材");

const fileSourceButton = source.match(/<button v-else-if="mediaMode === 'file'"[\s\S]*?<\/button>/)?.[0] ?? "";
assert.match(fileSourceButton, /@click="pickVideoFile"/, "打开文件选择框应只由文件名那一行触发");

// 用户选过本地视频后，仍应能通过独立入口恢复首页默认内置视频。
const restoreBuiltin = source.match(/async function restoreBuiltinVideoSource\(\) \{([\s\S]*?)\n\}/)?.[1] ?? "";
assert.ok(restoreBuiltin, "应存在恢复默认视频的处理函数");
assert.match(restoreBuiltin, /loadBuiltinVideoSource\(\)/, "恢复默认视频应复用内置视频路径加载逻辑");
assert.match(restoreBuiltin, /form\.value\.video_source\s*=\s*source/, "恢复默认视频应更新当前视频源");
assert.match(restoreBuiltin, /lastFileSource\.value\s*=\s*source/, "恢复默认视频应更新最近使用的视频源");
assert.match(restoreBuiltin, /persistForm\(\)/, "恢复默认视频后应持久化配置");
const restoreBuiltinButton = source.match(/<n-button[^>]*class="restore-builtin-button"[\s\S]*?<\/n-button>/)?.[0] ?? "";
assert.match(restoreBuiltinButton, /@click="restoreBuiltinVideoSource"/, "视频文件区应提供恢复默认入口");
assert.match(restoreBuiltinButton, /v-if="mediaMode === 'file'"/, "恢复默认入口只应出现在视频文件模式");
assert.match(restoreBuiltinButton, /:disabled="deviceLive"/, "设备运行中应禁用恢复默认入口");

const runRestore = new Function("state", `
  const { deviceLive, isTauri, message, loadBuiltinVideoSource, mediaMode, form, lastFileSource, persistForm } = state;
  return (async function () { ${restoreBuiltin} })();
`);
function restoreState() {
  const state = {
    deviceLive: { value: false },
    isTauri: true,
    message: { info() {}, warning() {} },
    loadBuiltinVideoSource: async () => "/resources/builtin-camera.mp4",
    mediaMode: { value: "file" },
    form: { value: { video_source: "/videos/custom.mp4" } },
    lastFileSource: { value: "/videos/custom.mp4" },
    savedSources: [],
  };
  return { ...state, persistForm: () => state.savedSources.push(state.form.value.video_source) };
}

const restored = restoreState();
await runRestore(restored);
assert.equal(restored.form.value.video_source, "/resources/builtin-camera.mp4", "应将自选视频恢复为内置视频");
assert.equal(restored.lastFileSource.value, restored.form.value.video_source, "切换来源模式后也应记住恢复的默认视频");
assert.deepEqual(restored.savedSources, ["/resources/builtin-camera.mp4"], "保存的配置应使用默认视频路径");

for (const scenario of ["running", "startedWhileLoading", "unavailable", "changedMode"]) {
  const state = restoreState();
  if (scenario === "running") state.deviceLive.value = true;
  if (scenario === "unavailable") state.loadBuiltinVideoSource = async () => null;
  if (scenario === "startedWhileLoading") state.loadBuiltinVideoSource = async () => {
    state.deviceLive.value = true;
    return "/resources/builtin-camera.mp4";
  };
  if (scenario === "changedMode") state.loadBuiltinVideoSource = async () => {
    state.mediaMode.value = "camera";
    return "/resources/builtin-camera.mp4";
  };
  await runRestore(state);
  assert.equal(state.form.value.video_source, "/videos/custom.mp4", `${scenario} 时应保留当前视频源`);
  assert.equal(state.lastFileSource.value, "/videos/custom.mp4", `${scenario} 时不应改写最近使用文件`);
  assert.deepEqual(state.savedSources, [], `${scenario} 时不应保存配置`);
}
