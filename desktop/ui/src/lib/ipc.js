const decoder = new TextDecoder();

export function invoke(cmd, args = {}) {
  return window.__TAURI__.core.invoke(cmd, args);
}

export function listen(event, handler) {
  return window.__TAURI__.event.listen(event, handler);
}

export function emit(event, payload) {
  return window.__TAURI__.event.emit(event, payload);
}

export function getCurrentWindow() {
  return window.__TAURI__.window.getCurrentWindow();
}

export function normalizePath(p) {
  if (!p) return '';
  let s = String(p).replace(/\\/g, '/');
  if (s.startsWith('//?/UNC/')) s = '//' + s.slice(8);
  else if (s.startsWith('//?/')) s = s.slice(4);
  return /^[a-z]:\//i.test(s) ? s.toLowerCase() : s;
}

export function samePath(a, b) {
  if (!a || !b) return false;
  return normalizePath(a) === normalizePath(b);
}

export function logJs(level, msg) {
  return invoke('log_js', { level, msg: String(msg) }).catch(() => {});
}

export function unpackBinaryFrame(buf) {
  const view = new DataView(buf);
  const sampleMs = view.getFloat64(0, true);
  const planMs = view.getFloat64(8, true);
  const packMs = view.getFloat64(16, true);
  const jsonLen = view.getUint32(24, true);
  const uploadCount = view.getUint32(28, true);
  const pageIndex = view.getUint32(32, true);
  const revision = Number(view.getBigUint64(36, true));
  let offset = 44;
  const lengths = new Array(uploadCount);
  let uploadBytes = 0;
  for (let i = 0; i < uploadCount; i++) {
    const len = view.getUint32(offset, true);
    lengths[i] = len;
    uploadBytes += len;
    offset += 4;
  }
  const plan = JSON.parse(decoder.decode(new Uint8Array(buf, offset, jsonLen)));
  offset += jsonLen;
  const byteArrays = new Array(uploadCount);
  for (let i = 0; i < uploadCount; i++) {
    byteArrays[i] = new Uint8Array(buf, offset, lengths[i]);
    offset += lengths[i];
  }
  return { sampleMs, planMs, packMs, pageIndex, revision, uploadCount, uploadBytes, plan, byteArrays };
}

const thumbUrlCache = new Map();

export async function fetchPageThumbnailUrl(revision, pageIndex, width = 360) {
  const key = `${revision}:${pageIndex}:${width}`;
  if (thumbUrlCache.has(key)) return thumbUrlCache.get(key);
  const buf = await invoke('render_page_thumbnail', { pageIndex, width });
  const blob = new Blob([buf], { type: 'image/png' });
  const url = URL.createObjectURL(blob);
  if (thumbUrlCache.size > 96) {
    const firstKey = thumbUrlCache.keys().next().value;
    URL.revokeObjectURL(thumbUrlCache.get(firstKey));
    thumbUrlCache.delete(firstKey);
  }
  thumbUrlCache.set(key, url);
  return url;
}
