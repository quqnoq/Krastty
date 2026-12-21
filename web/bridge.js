let scanner = null;
let scannerBox = null;

function storageGet(key) {
  return localStorage.getItem(key);
}

function storageSet(key, value) {
  localStorage.setItem(key, value);
}

function storageRemove(key) {
  localStorage.removeItem(key);
}

function showAlert(text) {
  alert(text);
}

function showConfirm(text) {
  return confirm(text);
}

function nowText() {
  return new Date().toLocaleString('id-ID');
}

function nowMillis() {
  return Date.now();
}

function vibrate() {
  if (navigator.vibrate) navigator.vibrate(70);
}

function scrollToId(id) {
  document.getElementById(id).scrollIntoView({ behavior: 'smooth' });
}

async function stopScanner() {
  const current = scanner;
  const box = scannerBox;
  scanner = null;
  scannerBox = null;
  if (!current) return;
  try {
    await current.stop();
    current.clear();
  } catch (_) {}
  box.style.display = 'none';
}

async function startScanner(id, onCode, onError) {
  await stopScanner();
  if (typeof Html5Qrcode === 'undefined') return onError('Library scanner belum dimuat.');
  scannerBox = document.getElementById(id);
  scannerBox.style.display = 'block';
  scanner = new Html5Qrcode(id);
  try {
    await scanner.start(
      { facingMode: 'environment' },
      { fps: 10, qrbox: { width: 240, height: 140 } },
      onCode,
      () => {}
    );
  } catch (_) {
    scanner = null;
    scannerBox.style.display = 'none';
    onError('Gagal membuka kamera. Pastikan izin kamera aktif.');
  }
}

async function printText(text) {
  const cap = window.Capacitor;
  if (cap && cap.isNativePlatform && cap.isNativePlatform()) {
    try {
      await cap.Plugins.Share.share({ title: 'Struk', text });
    } catch (_) {}
    return;
  }
  document.getElementById('print-area').textContent = text;
  window.print();
}

if ('serviceWorker' in navigator && !(window.Capacitor && window.Capacitor.isNativePlatform())) {
  navigator.serviceWorker.register('./sw.js').catch(() => {});
}
